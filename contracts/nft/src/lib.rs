#![no_std]
#![allow(clippy::duplicated_attributes)]

extern crate alloc;

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, vec, Address, Env, IntoVal, String, Symbol,
    Val, Vec,
};

mod errors;
pub mod event_topics;
mod storage;

pub use errors::NftError;

/// Maximum number of entries accepted by the batch NFT operations
/// (`mint_batch` and `burn_batch`).
///
/// Chosen as 100 because each batch entry writes several persistent keys
/// (owner, owner token list, owner token count, token TTLs) and emits an
/// event, so the Soroban per-invocation resource budget is the practical
/// ceiling. 100 keeps a full batch comfortably within the CPU/read-write
/// limits while still amortising the per-call overhead for bulk minting and
/// burning; larger batches must be split by the caller.
pub const MAX_BATCH_SIZE: u32 = 100;

#[cfg(any(test, feature = "testutils"))]
pub mod test_utils;

#[cfg(test)]
mod test;
#[cfg(test)]
mod test_auth;
#[cfg(test)]
mod test_events;
#[cfg(test)]
pub(crate) mod test_receivers;

// ── Storage Keys ────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NftKey {
    Owner(u64),
    OwnerTokens(Address),
    OwnerTokenCount(Address),
    BurnApproved(u64),
    Approval(Address, Address, u64),
    ApprovedOperator(u64),
    TokenCount,
    Admin,
    Name,
    Symbol,
    ProposedAdmin,
    Initialized,
    Paused,
    BaseUri,
    MetadataUri(u64),
}

// ── TTL ─────────────────────────────────────────────────────────────────────

/// Ledgers remaining before a TTL bump kicks in (~1 day).
const TTL_THRESHOLD: u32 = 17_280;

/// Ledgers to extend by once the threshold is hit (~30 days).
const TTL_EXTENSION: u32 = 518_400;

/// Maximum byte length accepted for a base URI or per-token metadata URI.
/// Keeps the instance/persistent storage entries bounded instead of growing
/// unboundedly with every `set_base_uri`/`set_token_uri` call.
const MAX_URI_LENGTH: u32 = 512;

// ── Contract ────────────────────────────────────────────────────────────────

#[contract]
pub struct NavinShipmentNft;

#[contractimpl]
impl NavinShipmentNft {
    /// Extend instance storage TTL to prevent premature contract expiration
    fn extend_instance_ttl(env: &Env) {
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, TTL_EXTENSION);
    }

    /// Extend persistent storage TTL for a specific owner's token list
    fn extend_persistent_ttl(env: &Env, owner: &Address) {
        for key in [
            NftKey::OwnerTokens(owner.clone()),
            NftKey::OwnerTokenCount(owner.clone()),
        ] {
            if env.storage().persistent().has(&key) {
                env.storage()
                    .persistent()
                    .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTENSION);
            }
        }
    }

    /// Extend TTL for all per-token persistent keys: Owner, MetadataUri, and BurnApproved.
    /// Call this whenever a token is accessed or modified to prevent archival of long-held tokens.
    fn extend_token_ttl(env: &Env, token_id: u64) {
        for key in [
            NftKey::Owner(token_id),
            NftKey::MetadataUri(token_id),
            NftKey::BurnApproved(token_id),
        ] {
            if env.storage().persistent().has(&key) {
                env.storage()
                    .persistent()
                    .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTENSION);
            }
        }
    }

    /// Initialize collection state atomically with deployment. The constructor
    /// permanently binds `admin` before the contract can be called.
    pub fn __constructor(
        env: Env,
        admin: Address,
        name: Symbol,
        symbol: Symbol,
    ) -> Result<(), NftError> {
        if name == symbol_short!("") || symbol == symbol_short!("") {
            return Err(NftError::InvalidNameOrSymbol);
        }
        env.storage().instance().set(&NftKey::Admin, &admin);
        env.storage().instance().set(&NftKey::Name, &name);
        env.storage().instance().set(&NftKey::Symbol, &symbol);
        env.storage().instance().set(&NftKey::TokenCount, &0_u64);
        env.storage().instance().set(&NftKey::Initialized, &true);
        env.events().publish(
            (event_topics::INIT, event_topics::EVENT_SCHEMA_VERSION),
            (admin, name, symbol, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Ok(())
    }

    /// Helper to enforce that contract recipients must opt-in via `can_receive_nft`
    fn check_contract_recipient_opt_in(
        env: &Env,
        to: &Address,
        token_id: u64,
    ) -> Result<(), NftError> {
        if Self::is_contract_address(to) {
            let accepts = env.try_invoke_contract::<bool, soroban_sdk::Error>(
                to,
                &Symbol::new(env, "can_receive_nft"),
                vec![env, token_id.into_val(env)],
            );
            if !matches!(accepts, Ok(Ok(true))) {
                return Err(NftError::TransferNotAllowed);
            }
        }
        Ok(())
    }

    /// Mint `token_id` to `to`.
    ///
    /// Re-minting after burn: `burn` removes the `Owner(token_id)` entry, so a
    /// burned `token_id` counts as unminted and may be minted again (by the
    /// admin). This is intentional — only a *currently owned* id is rejected
    /// with `TokenAlreadyMinted`.
    pub fn mint(env: Env, to: Address, token_id: u64) -> Result<u64, NftError> {
        Self::require_not_paused(&env)?;
        Self::require_admin(&env)?;

        if to == env.current_contract_address() {
            return Err(NftError::MintToContract);
        }

        Self::check_contract_recipient_opt_in(&env, &to, token_id)?;

        if env.storage().persistent().has(&NftKey::Owner(token_id)) {
            return Err(NftError::TokenAlreadyMinted);
        }

        env.storage()
            .persistent()
            .set(&NftKey::Owner(token_id), &to);

        Self::add_token_to_owner(&env, &to, token_id)?;

        let count: u64 = env
            .storage()
            .instance()
            .get(&NftKey::TokenCount)
            .unwrap_or(0);
        let count = count.checked_add(1).ok_or(NftError::Overflow)?;
        env.storage().instance().set(&NftKey::TokenCount, &count);

        env.events().publish(
            (event_topics::MINT, event_topics::EVENT_SCHEMA_VERSION),
            (token_id, to.clone(), env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Self::extend_persistent_ttl(&env, &to);
        Self::extend_token_ttl(&env, token_id);
        Ok(token_id)
    }

    /// Mint a batch of tokens; recipient and token ID vectors must be aligned.
    pub fn mint_batch(
        env: Env,
        recipients: Vec<Address>,
        token_ids: Vec<u64>,
    ) -> Result<(), NftError> {
        Self::require_not_paused(&env)?;
        Self::require_admin(&env)?;
        if recipients.is_empty() || recipients.len() != token_ids.len() {
            return Err(NftError::InvalidBatchLength);
        }
        if recipients.len() > MAX_BATCH_SIZE {
            return Err(NftError::BatchTooLarge);
        }

        let mut total_supply: u64 = env
            .storage()
            .instance()
            .get(&NftKey::TokenCount)
            .unwrap_or(0);
        for (to, token_id) in recipients.iter().zip(token_ids.iter()) {
            if to == env.current_contract_address() {
                return Err(NftError::MintToContract);
            }
            Self::check_contract_recipient_opt_in(&env, &to, token_id)?;
            if env.storage().persistent().has(&NftKey::Owner(token_id)) {
                return Err(NftError::TokenAlreadyMinted);
            }

            total_supply = total_supply.checked_add(1).ok_or(NftError::Overflow)?;
            env.storage()
                .persistent()
                .set(&NftKey::Owner(token_id), &to);
            Self::add_token_to_owner(&env, &to, token_id)?;
            Self::extend_persistent_ttl(&env, &to);
            Self::extend_token_ttl(&env, token_id);
            env.events().publish(
                (event_topics::MINT, event_topics::EVENT_SCHEMA_VERSION),
                (token_id, to, env.ledger().timestamp()),
            );
        }
        env.storage()
            .instance()
            .set(&NftKey::TokenCount, &total_supply);
        env.events().publish(
            (event_topics::MINT_BATCH, event_topics::EVENT_SCHEMA_VERSION),
            (token_ids, recipients, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Ok(())
    }

    /// Transfer a token owned by `from` to `to`.
    ///
    /// `data` is an optional payload that is forwarded to the recipient when
    /// the recipient is a contract implementing `on_nft_received`.
    pub fn transfer(
        env: Env,
        from: Address,
        to: Address,
        token_id: u64,
        data: Vec<Val>,
    ) -> Result<(), NftError> {
        Self::require_not_paused(&env)?;
        from.require_auth();

        let owner = Self::get_owner_inner(&env, token_id)?;
        if owner != from {
            return Err(NftError::NotOwner);
        }

        Self::transfer_token(&env, &from, &to, token_id, data)
    }

    /// Transfer a token on behalf of its owner using an active token approval.
    pub fn transfer_from(
        env: Env,
        operator: Address,
        from: Address,
        to: Address,
        token_id: u64,
        data: Vec<Val>,
    ) -> Result<(), NftError> {
        Self::require_not_paused(&env)?;
        operator.require_auth();

        let owner = Self::get_owner_inner(&env, token_id)?;
        if owner != from {
            return Err(NftError::NotOwner);
        }
        if Self::get_approved_inner(&env, token_id)? != Some(operator) {
            return Err(NftError::ApprovalNotActive);
        }

        Self::transfer_token(&env, &from, &to, token_id, data)
    }

    fn transfer_token(
        env: &Env,
        from: &Address,
        to: &Address,
        token_id: u64,
        data: Vec<Val>,
    ) -> Result<(), NftError> {
        if to == from {
            Self::extend_instance_ttl(env);
            return Ok(());
        }

        // Contract recipients must opt in to receiving NFTs before any state
        // is mutated, so a rejected transfer leaves the token untouched.
        Self::check_contract_recipient_opt_in(env, to, token_id)?;

        Self::clear_approval(env, from, token_id);
        // Burn consent belongs to the owner who gave it; it must never carry
        // over to the new owner.
        env.storage()
            .persistent()
            .remove(&NftKey::BurnApproved(token_id));
        env.storage().persistent().set(&NftKey::Owner(token_id), to);

        Self::remove_token_from_owner(env, from, token_id)?;
        Self::add_token_to_owner(env, to, token_id)?;

        // Publish the event and extend TTLs before invoking the callback
        // (checks-effects-interactions). A re-entrant receiver that
        // immediately transfers the token onward will therefore publish its
        // own xfer event *after* this one, which is the correct order:
        // events appear in the order ownership actually changed.
        env.events().publish(
            (event_topics::TRANSFER, event_topics::EVENT_SCHEMA_VERSION),
            (token_id, from.clone(), to.clone(), env.ledger().timestamp()),
        );

        Self::extend_instance_ttl(env);
        Self::extend_persistent_ttl(env, from);
        Self::extend_persistent_ttl(env, to);
        Self::extend_token_ttl(env, token_id);

        if Self::is_contract_address(to) {
            // Best effort: receivers that implement `on_nft_received` get the
            // transfer payload, receivers that do not are unaffected.
            // A failing callback does not revert the transfer; ownership has
            // already been recorded and the event published.
            let _ = env.try_invoke_contract::<(), soroban_sdk::Error>(
                to,
                &Symbol::new(env, "on_nft_received"),
                (from.clone(), token_id, data).into_val(env),
            );
        }

        Ok(())
    }

    fn is_contract_address(address: &Address) -> bool {
        // Soroban StrKeys use `C` for contracts and `G` for accounts.
        let mut strkey = [0_u8; 56];
        address.to_string().copy_into_slice(&mut strkey);
        strkey[0] == b'C'
    }

    /// Burn a token. The admin may burn any token; an owner must have
    /// approved the burn beforehand via `approve_burn`.
    pub fn burn(env: Env, caller: Address, token_id: u64) -> Result<(), NftError> {
        Self::require_not_paused(&env)?;
        caller.require_auth();

        let owner = Self::get_owner_inner(&env, token_id)?;
        let admin = Self::get_admin_inner(&env)?;

        if caller != owner && caller != admin {
            return Err(NftError::NotOwner);
        }

        // Check if burn is approved (unless caller is admin)
        if caller != admin {
            let burn_approved = env
                .storage()
                .persistent()
                .get(&NftKey::BurnApproved(token_id))
                .unwrap_or(false);
            if !burn_approved {
                return Err(NftError::BurnNotApproved);
            }
        }

        env.storage().persistent().remove(&NftKey::Owner(token_id));
        env.storage()
            .persistent()
            .remove(&NftKey::BurnApproved(token_id));
        Self::clear_approval(&env, &owner, token_id);
        Self::remove_token_from_owner(&env, &owner, token_id)?;

        let count: u64 = env
            .storage()
            .instance()
            .get(&NftKey::TokenCount)
            .unwrap_or(0);
        if count > 0 {
            env.storage()
                .instance()
                .set(&NftKey::TokenCount, &(count - 1));
        }

        env.events().publish(
            (event_topics::BURN, event_topics::EVENT_SCHEMA_VERSION),
            (token_id, caller, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Self::extend_persistent_ttl(&env, &owner);
        Ok(())
    }

    /// Burn a batch of tokens as the admin or as an owner of every token.
    /// Non-admin owners must have approved burning each token beforehand.
    pub fn burn_batch(env: Env, caller: Address, token_ids: Vec<u64>) -> Result<(), NftError> {
        Self::require_not_paused(&env)?;
        caller.require_auth();
        let admin = Self::get_admin_inner(&env)?;
        let is_admin = caller == admin;

        if token_ids.is_empty() {
            return Err(NftError::InvalidBatchLength);
        }
        if token_ids.len() > MAX_BATCH_SIZE {
            return Err(NftError::BatchTooLarge);
        }

        for token_id in token_ids.iter() {
            let owner = Self::get_owner_inner(&env, token_id)?;
            if !is_admin && caller != owner {
                return Err(NftError::NotOwner);
            }
            if !is_admin
                && !env
                    .storage()
                    .persistent()
                    .get(&NftKey::BurnApproved(token_id))
                    .unwrap_or(false)
            {
                return Err(NftError::BurnNotApproved);
            }

            env.storage().persistent().remove(&NftKey::Owner(token_id));
            env.storage()
                .persistent()
                .remove(&NftKey::BurnApproved(token_id));
            Self::clear_approval(&env, &owner, token_id);
            Self::remove_token_from_owner(&env, &owner, token_id)?;

            let count: u64 = env
                .storage()
                .instance()
                .get(&NftKey::TokenCount)
                .unwrap_or(0);
            let new_count = count.checked_sub(1).ok_or(NftError::Overflow)?;
            env.storage()
                .instance()
                .set(&NftKey::TokenCount, &new_count);
            Self::extend_persistent_ttl(&env, &owner);

            env.events().publish(
                (event_topics::BURN, event_topics::EVENT_SCHEMA_VERSION),
                (token_id, caller.clone(), env.ledger().timestamp()),
            );
        }

        env.events().publish(
            (event_topics::BURN_BATCH, event_topics::EVENT_SCHEMA_VERSION),
            (token_ids, caller, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Ok(())
    }

    /// Approve an operator to transfer this token. `None` means no expiration.
    ///
    /// Blocked while the contract is paused (`ContractPaused`), matching the
    /// token contract's `approve`: approvals staged during an incident would
    /// become exploitable the moment the contract is unpaused.
    pub fn approve(
        env: Env,
        operator: Address,
        token_id: u64,
        expiration_ledger: Option<u32>,
    ) -> Result<(), NftError> {
        Self::require_not_paused(&env)?;
        let owner = Self::get_owner_inner(&env, token_id)?;
        owner.require_auth();

        if operator == owner {
            return Err(NftError::SelfApproval);
        }

        if let Some(exp) = expiration_ledger {
            if exp < env.ledger().sequence() {
                return Err(NftError::InvalidExpirationLedger);
            }
        }

        Self::clear_approval(&env, &owner, token_id);
        env.storage().persistent().set(
            &NftKey::Approval(owner.clone(), operator.clone(), token_id),
            &expiration_ledger,
        );
        env.storage()
            .persistent()
            .set(&NftKey::ApprovedOperator(token_id), &operator);
        Self::extend_approval_ttl(&env, &owner, &operator, token_id);

        env.events().publish(
            (event_topics::APPROVAL, event_topics::EVENT_SCHEMA_VERSION),
            (
                owner.clone(),
                operator,
                token_id,
                expiration_ledger,
                env.ledger().timestamp(),
            ),
        );
        Self::extend_instance_ttl(&env);
        Self::extend_persistent_ttl(&env, &owner);
        Self::extend_token_ttl(&env, token_id);
        Ok(())
    }

    /// Revoke the current operator approval for this token.
    ///
    /// Deliberately allowed while the contract is paused: revoking only removes
    /// rights, so owners must be able to de-risk their tokens during an
    /// incident.
    pub fn revoke_approval(env: Env, operator: Address, token_id: u64) -> Result<(), NftError> {
        let owner = Self::get_owner_inner(&env, token_id)?;
        owner.require_auth();

        if env
            .storage()
            .persistent()
            .get::<_, Address>(&NftKey::ApprovedOperator(token_id))
            != Some(operator.clone())
        {
            return Err(NftError::ApprovalNotActive);
        }

        Self::clear_approval(&env, &owner, token_id);
        env.events().publish(
            (
                event_topics::APPROVAL_REVOKED,
                event_topics::EVENT_SCHEMA_VERSION,
            ),
            (owner.clone(), operator, token_id, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Self::extend_persistent_ttl(&env, &owner);
        Ok(())
    }

    /// Return the currently approved operator, or `None` if absent or expired.
    pub fn get_approved(env: Env, token_id: u64) -> Result<Option<Address>, NftError> {
        Self::extend_instance_ttl(&env);
        Self::get_approved_inner(&env, token_id)
    }

    /// Owner approval to burn this token. Required for owners; the admin may
    /// burn without it.
    ///
    /// Blocked while the contract is paused (`ContractPaused`), like `approve`.
    pub fn approve_burn(env: Env, token_id: u64) -> Result<(), NftError> {
        Self::require_not_paused(&env)?;
        let owner = Self::get_owner_inner(&env, token_id)?;
        owner.require_auth();

        env.storage()
            .persistent()
            .set(&NftKey::BurnApproved(token_id), &true);
        env.events().publish(
            (
                event_topics::BURN_APPROVED,
                event_topics::EVENT_SCHEMA_VERSION,
            ),
            (owner.clone(), token_id, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Self::extend_persistent_ttl(&env, &owner);
        Self::extend_token_ttl(&env, token_id);
        Ok(())
    }

    /// Withdraw a previously given burn approval. Only the current owner may
    /// revoke; a `burn_rv` event is emitted when an approval was removed.
    pub fn revoke_burn_approval(env: Env, token_id: u64) -> Result<(), NftError> {
        let owner = Self::get_owner_inner(&env, token_id)?;
        owner.require_auth();

        let key = NftKey::BurnApproved(token_id);
        if env.storage().persistent().get(&key).unwrap_or(false) {
            env.storage().persistent().remove(&key);
            env.events().publish(
                (
                    event_topics::BURN_APPROVAL_REVOKED,
                    event_topics::EVENT_SCHEMA_VERSION,
                ),
                (owner.clone(), token_id, env.ledger().timestamp()),
            );
        }
        Self::extend_instance_ttl(&env);
        Self::extend_persistent_ttl(&env, &owner);
        Ok(())
    }

    /// Whether the owner approved burning this token.
    pub fn is_burn_approved(env: Env, token_id: u64) -> bool {
        Self::extend_instance_ttl(&env);
        env.storage()
            .persistent()
            .get(&NftKey::BurnApproved(token_id))
            .unwrap_or(false)
    }

    /// Set the base URI used for every token without a dedicated metadata URI.
    ///
    /// Admin-only and allowed while the contract is paused, matching the token
    /// contract's `set_metadata`: metadata grants no rights over any token, and
    /// the admin may need to correct it during an incident.
    pub fn set_base_uri(env: Env, admin: Address, base_uri: String) -> Result<(), NftError> {
        admin.require_auth();
        if Self::get_admin_inner(&env)? != admin {
            return Err(NftError::NotAdmin);
        }
        Self::validate_uri(&base_uri)?;

        storage::set_base_uri(&env, &base_uri);
        env.events().publish(
            (event_topics::BASE_URI, event_topics::EVENT_SCHEMA_VERSION),
            (admin, base_uri, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Ok(())
    }

    /// Set the metadata URI of a single token; overrides the base URI.
    ///
    /// Admin-only and allowed while the contract is paused (see `set_base_uri`).
    pub fn set_token_uri(
        env: Env,
        admin: Address,
        token_id: u64,
        uri: String,
    ) -> Result<(), NftError> {
        admin.require_auth();
        if Self::get_admin_inner(&env)? != admin {
            return Err(NftError::NotAdmin);
        }
        Self::get_owner_inner(&env, token_id)?;
        Self::validate_uri(&uri)?;

        storage::set_metadata_uri(&env, token_id, &uri);
        env.storage().persistent().extend_ttl(
            &NftKey::MetadataUri(token_id),
            TTL_THRESHOLD,
            TTL_EXTENSION,
        );
        env.events().publish(
            (event_topics::TOKEN_URI, event_topics::EVENT_SCHEMA_VERSION),
            (admin, token_id, uri, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Ok(())
    }

    /// Reject empty or over-long URIs before they are persisted.
    fn validate_uri(uri: &String) -> Result<(), NftError> {
        let len = uri.len();
        if len == 0 || len > MAX_URI_LENGTH {
            return Err(NftError::InvalidUri);
        }
        Ok(())
    }

    /// Resolve the URI of a token: its metadata URI if set, otherwise the base
    /// URI with the token ID appended.
    pub fn get_token_uri(env: Env, token_id: u64) -> Result<String, NftError> {
        Self::extend_instance_ttl(&env);
        Self::extend_token_ttl(&env, token_id);
        Self::get_owner_inner(&env, token_id)?;

        if let Some(uri) = storage::get_metadata_uri(&env, token_id) {
            return Ok(uri);
        }

        let base_uri = storage::get_base_uri(&env).ok_or(NftError::BaseUriNotSet)?;
        Ok(append_token_id(&env, &base_uri, token_id))
    }

    /// Propose a new admin. The current admin stays in charge until the
    /// proposed admin accepts the transfer.
    pub fn transfer_admin(env: Env, admin: Address, new_admin: Address) -> Result<(), NftError> {
        admin.require_auth();
        if Self::get_admin_inner(&env)? != admin {
            return Err(NftError::NotAdmin);
        }
        if new_admin == admin {
            return Err(NftError::SameAccount);
        }

        env.storage()
            .instance()
            .set(&NftKey::ProposedAdmin, &new_admin);
        env.events().publish(
            (
                event_topics::ADMIN_PROPOSED,
                event_topics::EVENT_SCHEMA_VERSION,
            ),
            (admin, new_admin, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Ok(())
    }

    /// Cancel a pending admin transfer. Only the current admin can revoke it.
    pub fn cancel_admin_transfer(env: Env, admin: Address) -> Result<(), NftError> {
        admin.require_auth();
        if Self::get_admin_inner(&env)? != admin {
            return Err(NftError::NotAdmin);
        }

        let proposed_admin: Address = env
            .storage()
            .instance()
            .get(&NftKey::ProposedAdmin)
            .ok_or(NftError::NoProposedAdmin)?;
        env.storage().instance().remove(&NftKey::ProposedAdmin);
        env.events().publish(
            (
                event_topics::ADMIN_CANCELLED,
                event_topics::EVENT_SCHEMA_VERSION,
            ),
            (admin, proposed_admin, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Ok(())
    }

    /// Accept the pending admin transfer. The proposed admin must authorize it.
    pub fn accept_admin_transfer(env: Env) -> Result<(), NftError> {
        let old_admin = Self::get_admin_inner(&env)?;
        let proposed_admin: Address = env
            .storage()
            .instance()
            .get(&NftKey::ProposedAdmin)
            .ok_or(NftError::NoProposedAdmin)?;
        proposed_admin.require_auth();

        env.storage()
            .instance()
            .set(&NftKey::Admin, &proposed_admin);
        env.storage().instance().remove(&NftKey::ProposedAdmin);
        env.events().publish(
            (
                event_topics::ADMIN_TRANSFER,
                event_topics::EVENT_SCHEMA_VERSION,
            ),
            (old_admin, proposed_admin, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Ok(())
    }

    /// The admin proposed by the current admin, if any.
    pub fn get_proposed_admin(env: Env) -> Result<Address, NftError> {
        Self::extend_instance_ttl(&env);
        Self::get_admin_inner(&env)?;
        env.storage()
            .instance()
            .get(&NftKey::ProposedAdmin)
            .ok_or(NftError::NoProposedAdmin)
    }

    /// Pause the contract (admin only).
    ///
    /// While paused, `mint`, `mint_batch`, `transfer`, `transfer_from`, `burn`,
    /// `burn_batch`, `approve` and `approve_burn` fail with `ContractPaused`.
    /// `revoke_approval`, admin metadata writes (`set_base_uri`,
    /// `set_token_uri`), admin management and all reads stay available.
    pub fn pause(env: Env, admin: Address) -> Result<(), NftError> {
        admin.require_auth();
        if Self::get_admin_inner(&env)? != admin {
            return Err(NftError::NotAdmin);
        }
        env.storage().instance().set(&NftKey::Paused, &true);
        env.events().publish(
            (event_topics::PAUSED, event_topics::EVENT_SCHEMA_VERSION),
            (admin, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Ok(())
    }

    pub fn unpause(env: Env, admin: Address) -> Result<(), NftError> {
        admin.require_auth();
        if Self::get_admin_inner(&env)? != admin {
            return Err(NftError::NotAdmin);
        }
        env.storage().instance().set(&NftKey::Paused, &false);
        env.events().publish(
            (event_topics::UNPAUSED, event_topics::EVENT_SCHEMA_VERSION),
            (admin, env.ledger().timestamp()),
        );
        Self::extend_instance_ttl(&env);
        Ok(())
    }

    pub fn is_paused(env: Env) -> bool {
        Self::extend_instance_ttl(&env);
        env.storage()
            .instance()
            .get(&NftKey::Paused)
            .unwrap_or(false)
    }

    pub fn owner_of(env: Env, token_id: u64) -> Result<Address, NftError> {
        Self::extend_instance_ttl(&env);
        Self::extend_token_ttl(&env, token_id);
        Self::get_owner_inner(&env, token_id)
    }

    pub fn balance_of(env: Env, owner: Address) -> u64 {
        Self::extend_instance_ttl(&env);
        Self::extend_persistent_ttl(&env, &owner);
        Self::get_owner_token_count(&env, &owner)
    }

    pub fn tokens_of_owner(env: Env, owner: Address) -> Vec<u64> {
        Self::extend_instance_ttl(&env);
        Self::extend_persistent_ttl(&env, &owner);
        env.storage()
            .persistent()
            .get(&NftKey::OwnerTokens(owner))
            .unwrap_or_else(|| vec![&env])
    }

    pub fn total_supply(env: Env) -> u64 {
        Self::extend_instance_ttl(&env);
        env.storage()
            .instance()
            .get(&NftKey::TokenCount)
            .unwrap_or(0)
    }

    pub fn name(env: Env) -> Result<Symbol, NftError> {
        Self::extend_instance_ttl(&env);
        env.storage()
            .instance()
            .get(&NftKey::Name)
            .ok_or(NftError::NotInitialized)
    }

    pub fn nft_symbol(env: Env) -> Result<Symbol, NftError> {
        Self::extend_instance_ttl(&env);
        env.storage()
            .instance()
            .get(&NftKey::Symbol)
            .ok_or(NftError::NotInitialized)
    }

    pub fn get_admin(env: Env) -> Result<Address, NftError> {
        Self::extend_instance_ttl(&env);
        Self::get_admin_inner(&env)
    }

    fn get_owner_inner(env: &Env, token_id: u64) -> Result<Address, NftError> {
        env.storage()
            .persistent()
            .get(&NftKey::Owner(token_id))
            .ok_or(NftError::TokenDoesNotExist)
    }

    fn get_approved_inner(env: &Env, token_id: u64) -> Result<Option<Address>, NftError> {
        let owner = Self::get_owner_inner(env, token_id)?;
        let Some(operator) = env
            .storage()
            .persistent()
            .get::<_, Address>(&NftKey::ApprovedOperator(token_id))
        else {
            return Ok(None);
        };
        let approval_key = NftKey::Approval(owner.clone(), operator.clone(), token_id);
        let Some(expiration_ledger) = env
            .storage()
            .persistent()
            .get::<_, Option<u32>>(&approval_key)
        else {
            return Ok(None);
        };
        if expiration_ledger.is_some_and(|expiration| env.ledger().sequence() > expiration) {
            return Ok(None);
        }
        Self::extend_approval_ttl(env, &owner, &operator, token_id);
        Ok(Some(operator))
    }

    fn extend_approval_ttl(env: &Env, owner: &Address, operator: &Address, token_id: u64) {
        let approval_key = NftKey::Approval(owner.clone(), operator.clone(), token_id);
        let operator_key = NftKey::ApprovedOperator(token_id);
        if env.storage().persistent().has(&approval_key) {
            env.storage()
                .persistent()
                .extend_ttl(&approval_key, TTL_THRESHOLD, TTL_EXTENSION);
        }
        if env.storage().persistent().has(&operator_key) {
            env.storage()
                .persistent()
                .extend_ttl(&operator_key, TTL_THRESHOLD, TTL_EXTENSION);
        }
    }

    fn clear_approval(env: &Env, owner: &Address, token_id: u64) {
        if let Some(operator) = env
            .storage()
            .persistent()
            .get::<_, Address>(&NftKey::ApprovedOperator(token_id))
        {
            env.storage()
                .persistent()
                .remove(&NftKey::Approval(owner.clone(), operator, token_id));
            env.storage()
                .persistent()
                .remove(&NftKey::ApprovedOperator(token_id));
        }
    }

    fn get_admin_inner(env: &Env) -> Result<Address, NftError> {
        env.storage()
            .instance()
            .get(&NftKey::Admin)
            .ok_or(NftError::NotInitialized)
    }

    fn require_admin(env: &Env) -> Result<Address, NftError> {
        let admin = Self::get_admin_inner(env)?;
        admin.require_auth();
        Ok(admin)
    }

    fn require_not_paused(env: &Env) -> Result<(), NftError> {
        if env
            .storage()
            .instance()
            .get(&NftKey::Paused)
            .unwrap_or(false)
        {
            return Err(NftError::ContractPaused);
        }
        Ok(())
    }

    /// Returns the number of tokens held by `owner` without writing to storage.
    ///
    /// Owners without a stored `OwnerTokenCount` entry fall back to the length
    /// of their `OwnerTokens` list, then to 0. The count is only persisted by
    /// `add_token_to_owner` and `remove_token_from_owner`, so read-only queries
    /// such as `balance_of` never create entries for arbitrary addresses.
    fn get_owner_token_count(env: &Env, owner: &Address) -> u64 {
        if let Some(count) = env
            .storage()
            .persistent()
            .get(&NftKey::OwnerTokenCount(owner.clone()))
        {
            return count;
        }

        // Backfill counts for owners that already held tokens before this key
        // was introduced.
        env.storage()
            .persistent()
            .get::<_, Vec<u64>>(&NftKey::OwnerTokens(owner.clone()))
            .map(|tokens| tokens.len() as u64)
            .unwrap_or(0)
    }

    fn add_token_to_owner(env: &Env, owner: &Address, token_id: u64) -> Result<(), NftError> {
        let mut tokens: Vec<u64> = env
            .storage()
            .persistent()
            .get(&NftKey::OwnerTokens(owner.clone()))
            .unwrap_or_else(|| vec![env]);
        let count = Self::get_owner_token_count(env, owner)
            .checked_add(1)
            .ok_or(NftError::Overflow)?;
        tokens.push_back(token_id);
        env.storage()
            .persistent()
            .set(&NftKey::OwnerTokens(owner.clone()), &tokens);
        env.storage()
            .persistent()
            .set(&NftKey::OwnerTokenCount(owner.clone()), &count);
        Ok(())
    }

    fn remove_token_from_owner(env: &Env, owner: &Address, token_id: u64) -> Result<(), NftError> {
        let tokens: Vec<u64> = env
            .storage()
            .persistent()
            .get(&NftKey::OwnerTokens(owner.clone()))
            .unwrap_or_else(|| vec![env]);
        let count = Self::get_owner_token_count(env, owner)
            .checked_sub(1)
            .ok_or(NftError::Overflow)?;
        let mut new_tokens: Vec<u64> = vec![env];
        for id in tokens.iter() {
            if id != token_id {
                new_tokens.push_back(id);
            }
        }
        if new_tokens.is_empty() {
            env.storage()
                .persistent()
                .remove(&NftKey::OwnerTokens(owner.clone()));
        } else {
            env.storage()
                .persistent()
                .set(&NftKey::OwnerTokens(owner.clone()), &new_tokens);
        }
        if count == 0 {
            env.storage()
                .persistent()
                .remove(&NftKey::OwnerTokenCount(owner.clone()));
        } else {
            env.storage()
                .persistent()
                .set(&NftKey::OwnerTokenCount(owner.clone()), &count);
        }
        Ok(())
    }
}

/// Append the decimal representation of `token_id` to `base_uri`.
fn append_token_id(env: &Env, base_uri: &String, token_id: u64) -> String {
    let mut digits = [0u8; 20];
    let mut value = token_id;
    let mut start = digits.len();

    loop {
        start -= 1;
        digits[start] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }

    let base_len = base_uri.len() as usize;
    let mut bytes = alloc::vec::Vec::with_capacity(base_len + (digits.len() - start));
    bytes.resize(base_len, 0);
    base_uri.copy_into_slice(&mut bytes);
    bytes.extend_from_slice(&digits[start..]);
    String::from_bytes(env, &bytes)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::test_receivers::{AcceptingReceiver, AcceptingReceiverClient};
    use soroban_sdk::testutils::{Address as _, Ledger as _};

    #[contract]
    struct ReceiverWithoutCallback;

    #[contractimpl]
    impl ReceiverWithoutCallback {
        pub fn unrelated(_env: Env) {}
    }

    fn setup() -> (Env, Address, NavinShipmentNftClient<'static>) {
        let (env, admin) = test_utils::setup_env();
        let contract_id = env.register(
            NavinShipmentNft,
            (
                admin.clone(),
                symbol_short!("NavinNFT"),
                symbol_short!("NNFT"),
            ),
        );
        let client = NavinShipmentNftClient::new(&env, &contract_id);
        (env, admin, client)
    }

    #[test]
    fn test_constructor_initializes_metadata() {
        let (_env, admin, client) = setup();
        assert_eq!(client.name(), symbol_short!("NavinNFT"));
        assert_eq!(client.nft_symbol(), symbol_short!("NNFT"));
        assert_eq!(client.get_admin(), admin);
    }

    #[test]
    fn test_collection_cannot_be_initialized_after_deployment() {
        let env = Env::default();
        let admin = Address::generate(&env);
        let attacker = Address::generate(&env);
        let contract_id = env.register(
            NavinShipmentNft,
            (
                admin.clone(),
                symbol_short!("NavinNFT"),
                symbol_short!("NNFT"),
            ),
        );
        env.mock_all_auths();
        let args = vec![
            &env,
            attacker.into_val(&env),
            symbol_short!("Captured").into_val(&env),
            symbol_short!("CAP").into_val(&env),
        ];

        let result = env.try_invoke_contract::<(), soroban_sdk::Error>(
            &contract_id,
            &Symbol::new(&env, "initialize"),
            args,
        );
        assert!(!matches!(result, Ok(Ok(()))));
        assert_eq!(
            NavinShipmentNftClient::new(&env, &contract_id).get_admin(),
            admin
        );
    }

    #[test]
    fn test_nft_error_equality() {
        assert_eq!(NftError::NotOwner, NftError::NotOwner);
        assert_ne!(NftError::NotOwner, NftError::NotAdmin);
    }

    #[test]
    fn test_admin_transfer_requires_proposal_and_acceptance() {
        let (env, admin, client) = setup();
        let new_admin = Address::generate(&env);

        client.transfer_admin(&admin, &new_admin);
        assert_eq!(client.get_admin(), admin);
        assert_eq!(client.get_proposed_admin(), new_admin);

        client.accept_admin_transfer();
        assert_eq!(client.get_admin(), new_admin);
        assert_eq!(
            client.try_get_proposed_admin(),
            Err(Ok(NftError::NoProposedAdmin))
        );
    }

    #[test]
    fn test_admin_transfer_rejects_self_nomination() {
        let (_env, admin, client) = setup();
        assert_eq!(
            client.try_transfer_admin(&admin, &admin),
            Err(Ok(NftError::SameAccount))
        );
        assert_eq!(
            client.try_get_proposed_admin(),
            Err(Ok(NftError::NoProposedAdmin))
        );
    }

    #[test]
    fn test_cancel_admin_transfer_revokes_proposal() {
        let (env, admin, client) = setup();
        let new_admin = Address::generate(&env);

        client.transfer_admin(&admin, &new_admin);
        assert_eq!(client.get_proposed_admin(), new_admin);

        client.cancel_admin_transfer(&admin);
        assert_eq!(
            client.try_get_proposed_admin(),
            Err(Ok(NftError::NoProposedAdmin))
        );
        assert_eq!(client.get_admin(), admin);
    }

    #[test]
    fn test_cancel_admin_transfer_rejects_non_admin_and_missing_proposal() {
        let (env, admin, client) = setup();
        let non_admin = Address::generate(&env);
        assert_eq!(
            client.try_cancel_admin_transfer(&non_admin),
            Err(Ok(NftError::NotAdmin))
        );
        assert_eq!(
            client.try_cancel_admin_transfer(&admin),
            Err(Ok(NftError::NoProposedAdmin))
        );

        let new_admin = Address::generate(&env);
        client.transfer_admin(&admin, &new_admin);
        assert_eq!(
            client.try_cancel_admin_transfer(&non_admin),
            Err(Ok(NftError::NotAdmin))
        );
        assert_eq!(client.get_proposed_admin(), new_admin);
    }

    #[test]
    fn test_long_metadata_is_preserved() {
        let env = Env::default();
        let admin = Address::generate(&env);
        let name = symbol_short!("NavinNFT");
        let symbol = symbol_short!("NNFT");
        let contract_id = env.register(
            NavinShipmentNft,
            (admin.clone(), name.clone(), symbol.clone()),
        );
        let client = NavinShipmentNftClient::new(&env, &contract_id);

        assert_eq!(client.name(), name);
        assert_eq!(client.nft_symbol(), symbol);
    }

    #[test]
    fn test_mint_and_owner() {
        let (env, _admin, client) = setup();
        let recipient = test_utils::account_address(&env, 0);
        let token_id = client.mint(&recipient, &42);
        assert_eq!(token_id, 42);
        assert_eq!(client.owner_of(&42), recipient);
        assert_eq!(client.total_supply(), 1);
    }

    #[test]
    fn test_mint_to_accepting_receiver_succeeds() {
        let (env, _admin, client) = setup();
        let receiver = env.register(AcceptingReceiver, ());
        let token_id = client.mint(&receiver, &42);
        assert_eq!(token_id, 42);
        assert_eq!(client.owner_of(&42), receiver);
        assert_eq!(client.balance_of(&receiver), 1);
    }

    #[test]
    fn test_mint_to_contract_without_receiver_callback_fails() {
        let (env, _admin, client) = setup();
        let receiver = env.register(ReceiverWithoutCallback, ());
        let result = client.try_mint(&receiver, &42);
        assert_eq!(result, Err(Ok(NftError::TransferNotAllowed)));
        assert_eq!(client.total_supply(), 0);
    }

    #[test]
    fn test_mint_batch_to_contract_without_receiver_callback_fails() {
        let (env, _admin, client) = setup();
        let receiver = env.register(ReceiverWithoutCallback, ());
        let recipients = vec![&env, receiver];
        let token_ids = vec![&env, 42_u64];
        let result = client.try_mint_batch(&recipients, &token_ids);
        assert_eq!(result, Err(Ok(NftError::TransferNotAllowed)));
        assert_eq!(client.total_supply(), 0);
    }

    #[test]
    fn test_mint_duplicate_fails() {
        let (env, _admin, client) = setup();
        let recipient = test_utils::account_address(&env, 0);
        client.mint(&recipient, &1);
        let result = client.try_mint(&recipient, &1);
        assert_eq!(result, Err(Ok(NftError::TokenAlreadyMinted)));
    }

    #[test]
    fn test_mint_batch_assigns_one_hundred_tokens() {
        let (env, _admin, client) = setup();
        let recipient = test_utils::account_address(&env, 0);
        let mut recipients = Vec::new(&env);
        let mut token_ids = Vec::new(&env);
        for token_id in 1..=100 {
            recipients.push_back(recipient.clone());
            token_ids.push_back(token_id);
        }

        client.mint_batch(&recipients, &token_ids);

        assert_eq!(client.balance_of(&recipient), 100);
        assert_eq!(client.total_supply(), 100);
        for token_id in token_ids.iter() {
            assert_eq!(client.owner_of(&token_id), recipient);
        }
    }

    #[test]
    fn test_mint_batch_rejects_mismatched_vectors() {
        let (env, _admin, client) = setup();
        let recipient = test_utils::account_address(&env, 0);
        let recipients = vec![&env, recipient];
        let token_ids = vec![&env, 1_u64, 2_u64];

        assert_eq!(
            client.try_mint_batch(&recipients, &token_ids),
            Err(Ok(NftError::InvalidBatchLength))
        );
        assert_eq!(client.total_supply(), 0);
    }

    #[test]
    fn test_mint_batch_rejects_empty_batch() {
        let (env, _admin, client) = setup();
        assert_eq!(
            client.try_mint_batch(&Vec::new(&env), &Vec::new(&env)),
            Err(Ok(NftError::InvalidBatchLength))
        );
        assert_eq!(client.total_supply(), 0);
    }

    #[test]
    fn test_mint_batch_accepts_max_batch() {
        let (env, _admin, client) = setup();
        let recipient = Address::generate(&env);
        let mut recipients = Vec::new(&env);
        let mut token_ids = Vec::new(&env);
        for token_id in 1..=MAX_BATCH_SIZE as u64 {
            recipients.push_back(recipient.clone());
            token_ids.push_back(token_id);
        }

        client.mint_batch(&recipients, &token_ids);
        assert_eq!(client.total_supply(), MAX_BATCH_SIZE as u64);
        assert_eq!(client.balance_of(&recipient), MAX_BATCH_SIZE as u64);
    }

    #[test]
    fn test_mint_batch_rejects_over_max_batch() {
        let (env, _admin, client) = setup();
        let recipient = Address::generate(&env);
        let mut recipients = Vec::new(&env);
        let mut token_ids = Vec::new(&env);
        for token_id in 1..=MAX_BATCH_SIZE as u64 + 1 {
            recipients.push_back(recipient.clone());
            token_ids.push_back(token_id);
        }

        assert_eq!(
            client.try_mint_batch(&recipients, &token_ids),
            Err(Ok(NftError::BatchTooLarge)),
            "MAX_BATCH_SIZE + 1 tokens must fail fast"
        );
        assert_eq!(client.total_supply(), 0);
    }

    #[test]
    fn test_burn_batch_rejects_empty_batch() {
        let (env, admin, client) = setup();
        assert_eq!(
            client.try_burn_batch(&admin, &Vec::new(&env)),
            Err(Ok(NftError::InvalidBatchLength))
        );
    }

    #[test]
    fn test_burn_batch_accepts_max_batch() {
        let (env, admin, client) = setup();
        let owner = Address::generate(&env);
        let mut recipients = Vec::new(&env);
        let mut token_ids = Vec::new(&env);
        for token_id in 1..=MAX_BATCH_SIZE as u64 {
            recipients.push_back(owner.clone());
            token_ids.push_back(token_id);
        }
        client.mint_batch(&recipients, &token_ids);

        client.burn_batch(&admin, &token_ids);
        assert_eq!(client.total_supply(), 0);
        assert_eq!(client.balance_of(&owner), 0);
    }

    #[test]
    fn test_burn_batch_rejects_over_max_batch() {
        let (env, admin, client) = setup();
        let mut token_ids = Vec::new(&env);
        for token_id in 1..=MAX_BATCH_SIZE as u64 + 1 {
            token_ids.push_back(token_id);
        }

        assert_eq!(
            client.try_burn_batch(&admin, &token_ids),
            Err(Ok(NftError::BatchTooLarge)),
            "MAX_BATCH_SIZE + 1 tokens must fail fast"
        );
    }

    #[test]
    fn test_transfer() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 1);
        // A plain account holder accepts every token.
        let bob = test_utils::account_address(&env, 0);
        client.mint(&alice, &1);
        client.transfer(&alice, &bob, &1, &Vec::new(&env));
        assert_eq!(client.owner_of(&1), bob);
        assert_eq!(client.balance_of(&alice), 0);
        assert_eq!(client.balance_of(&bob), 1);
    }

    #[test]
    fn test_transfer_forwards_data_to_receiver() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        let bob = env.register(AcceptingReceiver, ());
        client.mint(&alice, &1);

        let mut data = Vec::new(&env);
        data.push_back(42_u32.into_val(&env));
        client.transfer(&alice, &bob, &1, &data);

        let receiver = AcceptingReceiverClient::new(&env, &bob);
        assert_eq!(receiver.last_received_token(), 1);
        assert_eq!(receiver.last_received_data(), data);
    }

    #[test]
    fn test_transfer_to_contract_without_receiver_callback_fails() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        let receiver = env.register(ReceiverWithoutCallback, ());
        client.mint(&alice, &1);

        let result = client.try_transfer(&alice, &receiver, &1, &Vec::new(&env));

        assert_eq!(result, Err(Ok(NftError::TransferNotAllowed)));
        assert_eq!(client.owner_of(&1), alice);
        assert_eq!(client.balance_of(&receiver), 0);
    }

    #[test]
    fn test_transfer_not_owner_fails() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        let bob = test_utils::account_address(&env, 1);
        client.mint(&alice, &1);
        let result = client.try_transfer(&bob, &alice, &1, &Vec::new(&env));
        assert!(result.is_err());
    }

    #[test]
    fn test_approved_operator_can_transfer_within_expiration() {
        let (env, _admin, client) = setup();
        let owner = test_utils::account_address(&env, 1);
        let operator = Address::generate(&env);
        let recipient = test_utils::account_address(&env, 0);
        client.mint(&owner, &1);
        client.approve(&operator, &1, &Some(10_u32));
        assert_eq!(client.get_approved(&1), Some(operator.clone()));

        env.ledger().with_mut(|ledger| ledger.sequence_number = 10);
        client.transfer_from(&operator, &owner, &recipient, &1, &Vec::new(&env));
        assert_eq!(client.owner_of(&1), recipient);
        assert_eq!(client.get_approved(&1), None);
    }

    #[test]
    fn test_approved_operator_cannot_transfer_after_expiration() {
        let (env, _admin, client) = setup();
        let owner = test_utils::account_address(&env, 1);
        let operator = Address::generate(&env);
        let recipient = test_utils::account_address(&env, 0);
        client.mint(&owner, &1);
        client.approve(&operator, &1, &Some(10_u32));

        env.ledger().with_mut(|ledger| ledger.sequence_number = 11);
        assert_eq!(client.get_approved(&1), None);
        assert_eq!(
            client.try_transfer_from(&operator, &owner, &recipient, &1, &Vec::new(&env)),
            Err(Ok(NftError::ApprovalNotActive))
        );
        assert_eq!(client.owner_of(&1), owner);
    }

    #[test]
    fn test_approve_rejects_past_expiration_ledger() {
        let (env, _admin, client) = setup();
        let owner = Address::generate(&env);
        let operator = Address::generate(&env);
        client.mint(&owner, &1);
        env.ledger().with_mut(|l| l.sequence_number = 100);

        let res = client.try_approve(&operator, &1, &Some(99_u32));
        assert_eq!(res, Err(Ok(NftError::InvalidExpirationLedger)));
    }

    #[test]
    fn test_approve_rejects_self_approval() {
        let (env, _admin, client) = setup();
        let owner = Address::generate(&env);
        client.mint(&owner, &1);

        let res = client.try_approve(&owner, &1, &None);
        assert_eq!(res, Err(Ok(NftError::SelfApproval)));
    }

    #[test]
    fn test_revoke_approval_rejects_unapproved_operator() {
        let (env, _admin, client) = setup();
        let owner = Address::generate(&env);
        let operator = Address::generate(&env);
        client.mint(&owner, &1);

        // No approval active
        let res = client.try_revoke_approval(&operator, &1);
        assert_eq!(res, Err(Ok(NftError::ApprovalNotActive)));

        // Different operator approved
        let other_operator = Address::generate(&env);
        client.approve(&other_operator, &1, &None);
        let res2 = client.try_revoke_approval(&operator, &1);
        assert_eq!(res2, Err(Ok(NftError::ApprovalNotActive)));
    }

    #[test]
    fn test_transfer_from_rejects_not_owner() {
        let (env, _admin, client) = setup();
        let owner = Address::generate(&env);
        let non_owner = Address::generate(&env);
        let operator = Address::generate(&env);
        let recipient = test_utils::account_address(&env, 0);
        client.mint(&owner, &1);
        client.approve(&operator, &1, &None);

        let res = client.try_transfer_from(&operator, &non_owner, &recipient, &1, &Vec::new(&env));
        assert_eq!(res, Err(Ok(NftError::NotOwner)));
    }

    #[test]
    fn test_owner_can_revoke_approval() {
        let (env, _admin, client) = setup();
        let owner = test_utils::account_address(&env, 0);
        let operator = Address::generate(&env);
        client.mint(&owner, &1);
        client.approve(&operator, &1, &None);
        client.revoke_approval(&operator, &1);
        assert_eq!(client.get_approved(&1), None);
    }

    #[test]
    fn test_burn_by_owner() {
        let (env, _admin, client) = setup();
        let owner = test_utils::account_address(&env, 0);
        client.mint(&owner, &1);
        assert_eq!(client.total_supply(), 1);
        assert_eq!(client.balance_of(&owner), 1);
        client.approve_burn(&1);
        client.burn(&owner, &1);
        assert_eq!(client.total_supply(), 0);
        assert_eq!(client.balance_of(&owner), 0);
        assert!(client.try_owner_of(&1).is_err());
    }

    #[test]
    fn test_burn_by_admin() {
        let (env, admin, client) = setup();
        let owner = test_utils::account_address(&env, 0);
        client.mint(&owner, &1);
        client.burn(&admin, &1);
        assert_eq!(client.total_supply(), 0);
        assert_eq!(client.balance_of(&owner), 0);
    }

    #[test]
    fn test_burn_without_approval_fails() {
        let (env, _admin, client) = setup();
        let owner = test_utils::account_address(&env, 0);
        client.mint(&owner, &1);
        assert_eq!(
            client.try_burn(&owner, &1),
            Err(Ok(NftError::BurnNotApproved))
        );
        assert_eq!(client.owner_of(&1), owner);
    }

    #[test]
    fn test_admin_burn_batch_removes_tokens() {
        let (env, admin, client) = setup();
        let owner = test_utils::account_address(&env, 0);
        let mut recipients = Vec::new(&env);
        let mut token_ids = Vec::new(&env);
        for token_id in 1..=10 {
            recipients.push_back(owner.clone());
            token_ids.push_back(token_id);
        }
        client.mint_batch(&recipients, &token_ids);

        client.burn_batch(&admin, &token_ids);

        assert_eq!(client.total_supply(), 0);
        assert_eq!(client.balance_of(&owner), 0);
        for token_id in token_ids.iter() {
            assert!(client.try_owner_of(&token_id).is_err());
        }
    }

    #[test]
    fn test_owner_can_burn_batch_after_approving_each_token() {
        let (env, _admin, client) = setup();
        let owner = test_utils::account_address(&env, 0);
        let mut recipients = Vec::new(&env);
        let mut token_ids = Vec::new(&env);
        for token_id in 1..=3 {
            recipients.push_back(owner.clone());
            token_ids.push_back(token_id);
        }
        client.mint_batch(&recipients, &token_ids);
        for token_id in token_ids.iter() {
            client.approve_burn(&token_id);
        }

        client.burn_batch(&owner, &token_ids);

        assert_eq!(client.total_supply(), 0);
        assert_eq!(client.balance_of(&owner), 0);
    }

    #[test]
    fn test_burn_unauthenticated_fails() {
        let env_strict = Env::default();
        let admin = Address::generate(&env_strict);
        let cid_strict = env_strict.register(
            NavinShipmentNft,
            (admin, symbol_short!("NavinNFT"), symbol_short!("NNFT")),
        );
        let client_strict = NavinShipmentNftClient::new(&env_strict, &cid_strict);

        // Since auth is required as the first line of burn, calling try_burn without mock_all_auths fails auth
        let caller = Address::generate(&env_strict);
        let res = client_strict.try_burn(&caller, &100);
        assert!(res.is_err());
    }

    #[test]
    fn test_double_burn_fails() {
        let (env, _admin, client) = setup();
        let owner = test_utils::account_address(&env, 0);
        client.mint(&owner, &1);
        client.approve_burn(&1);
        client.burn(&owner, &1);
        let result = client.try_burn(&owner, &1);
        assert_eq!(result, Err(Ok(NftError::TokenDoesNotExist)));
        assert_eq!(client.total_supply(), 0);
    }

    #[test]
    fn test_remint_after_burn_succeeds() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        let bob = test_utils::account_address(&env, 1);
        client.mint(&alice, &1);
        client.approve_burn(&1);
        client.burn(&alice, &1);

        // A burned id is free again (see the doc comment on `mint`).
        assert_eq!(client.mint(&bob, &1), 1);
        assert_eq!(client.owner_of(&1), bob);
        assert_eq!(client.balance_of(&alice), 0);
        assert_eq!(client.balance_of(&bob), 1);
        assert_eq!(client.total_supply(), 1);
    }

    #[test]
    fn test_burn_by_unrelated_caller_fails() {
        let (env, _admin, client) = setup();
        let owner = test_utils::account_address(&env, 0);
        let stranger = Address::generate(&env);
        client.mint(&owner, &1);
        let result = client.try_burn(&stranger, &1);
        assert_eq!(result, Err(Ok(NftError::NotOwner)));
        assert_eq!(client.owner_of(&1), owner);
        assert_eq!(client.total_supply(), 1);
    }

    #[test]
    fn test_balance_of() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        let bob = test_utils::account_address(&env, 1);
        client.mint(&alice, &1);
        client.mint(&alice, &2);
        client.mint(&bob, &3);
        assert_eq!(client.balance_of(&alice), 2);
        assert_eq!(client.balance_of(&bob), 1);
    }

    #[test]
    fn test_balance_of_non_sequential_ids() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        client.mint(&alice, &42);
        client.mint(&alice, &9999);
        assert_eq!(client.balance_of(&alice), 2);
        assert_eq!(client.total_supply(), 2);
    }

    #[test]
    fn test_balance_of_after_one_thousand_mints() {
        let (env, _admin, client) = setup();
        let owner = test_utils::account_address(&env, 0);

        env.cost_estimate().budget().reset_unlimited();
        for token_id in 1..=1_000 {
            client.mint(&owner, &token_id);
        }
        let balance = client.balance_of(&owner);
        env.cost_estimate().budget().reset_default();

        assert_eq!(balance, 1_000);
    }

    #[test]
    fn test_balance_of_unknown_address_does_not_write_storage() {
        let (env, _admin, client) = setup();
        let stranger = test_utils::account_address(&env, 5);

        assert_eq!(client.balance_of(&stranger), 0);

        let (has_tokens, has_count) = env.as_contract(&client.address, || {
            (
                env.storage()
                    .persistent()
                    .has(&NftKey::OwnerTokens(stranger.clone())),
                env.storage()
                    .persistent()
                    .has(&NftKey::OwnerTokenCount(stranger.clone())),
            )
        });
        assert!(!has_tokens);
        assert!(!has_count);
    }

    #[test]
    fn test_last_token_burned_removes_owner_storage() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        client.mint(&alice, &1);
        assert_eq!(client.balance_of(&alice), 1);

        client.approve_burn(&1);
        client.burn(&alice, &1);

        assert_eq!(client.balance_of(&alice), 0);

        let (has_tokens, has_count) = env.as_contract(&client.address, || {
            (
                env.storage()
                    .persistent()
                    .has(&NftKey::OwnerTokens(alice.clone())),
                env.storage()
                    .persistent()
                    .has(&NftKey::OwnerTokenCount(alice.clone())),
            )
        });
        assert!(!has_tokens);
        assert!(!has_count);
    }

    #[test]
    fn test_last_token_transferred_removes_sender_storage() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        let bob = env.register(AcceptingReceiver, ());
        client.mint(&alice, &1);
        assert_eq!(client.balance_of(&alice), 1);

        client.transfer(&alice, &bob, &1, &Vec::new(&env));

        assert_eq!(client.balance_of(&alice), 0);
        assert_eq!(client.balance_of(&bob), 1);

        let (has_tokens, has_count) = env.as_contract(&client.address, || {
            (
                env.storage()
                    .persistent()
                    .has(&NftKey::OwnerTokens(alice.clone())),
                env.storage()
                    .persistent()
                    .has(&NftKey::OwnerTokenCount(alice.clone())),
            )
        });
        assert!(!has_tokens);
        assert!(!has_count);
    }

    #[test]
    fn test_balance_of_backfills_legacy_owner_without_writing_count() {
        let (env, _admin, client) = setup();
        let legacy_owner = test_utils::account_address(&env, 6);
        let tokens: Vec<u64> = vec![&env, 11_u64, 22_u64];
        env.as_contract(&client.address, || {
            env.storage()
                .persistent()
                .set(&NftKey::OwnerTokens(legacy_owner.clone()), &tokens);
        });

        assert_eq!(client.balance_of(&legacy_owner), 2);

        let has_count = env.as_contract(&client.address, || {
            env.storage()
                .persistent()
                .has(&NftKey::OwnerTokenCount(legacy_owner.clone()))
        });
        assert!(!has_count);

        // The next write persists the backfilled count plus the new token.
        client.mint(&legacy_owner, &33);
        assert_eq!(client.balance_of(&legacy_owner), 3);
        let stored_count = env.as_contract(&client.address, || {
            env.storage()
                .persistent()
                .get::<_, u64>(&NftKey::OwnerTokenCount(legacy_owner.clone()))
        });
        assert_eq!(stored_count, Some(3));
    }

    #[test]
    fn test_tokens_of_owner_tracks_mint() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        assert_eq!(client.tokens_of_owner(&alice), vec![&env]);
        client.mint(&alice, &7);
        client.mint(&alice, &42);
        assert_eq!(client.tokens_of_owner(&alice), vec![&env, 7_u64, 42_u64]);
    }

    #[test]
    fn test_tokens_of_owner_moves_on_transfer() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        let bob = env.register(AcceptingReceiver, ());
        client.mint(&alice, &1);
        client.mint(&alice, &2);
        client.transfer(&alice, &bob, &1, &Vec::new(&env));
        assert_eq!(client.tokens_of_owner(&alice), vec![&env, 2_u64]);
        assert_eq!(client.tokens_of_owner(&bob), vec![&env, 1_u64]);
    }

    #[test]
    fn test_tokens_of_owner_pruned_on_burn() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        client.mint(&alice, &1);
        client.mint(&alice, &2);
        client.approve_burn(&1);
        client.burn(&alice, &1);
        assert_eq!(client.tokens_of_owner(&alice), vec![&env, 2_u64]);
        client.approve_burn(&2);
        client.burn(&alice, &2);
        assert_eq!(client.tokens_of_owner(&alice), vec![&env]);
        assert_eq!(client.balance_of(&alice), 0);
    }

    #[test]
    fn test_token_not_found() {
        let (env, _, client) = setup();
        assert!(client.try_owner_of(&999).is_err());
        let _ = env;
    }

    #[test]
    fn test_self_transfer_noop() {
        let (env, _admin, client) = setup();
        let alice = test_utils::account_address(&env, 0);
        client.mint(&alice, &1);
        client.transfer(&alice, &alice, &1, &Vec::new(&env));
        assert_eq!(client.owner_of(&1), alice);
    }
}
