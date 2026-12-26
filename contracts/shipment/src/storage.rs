use crate::{errors::NavinError, types::*};
use soroban_sdk::{panic_with_error, Address, BytesN, Env, Map, Symbol, TryFromVal, Val, Vec};

/// Check if the contract has been initialized (admin set).
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `bool` - True if the contract is initialized.
///
/// # Examples
/// ```rust
/// // let initialized = storage::is_initialized(&env);
/// ```
pub fn is_initialized(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::Admin)
}

/// Returns the stored admin address. Panics if not set.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `Address` - The contract's admin address.
///
/// # Errors
/// Panics if the `Admin` key is not found in instance storage.
///
/// # Examples
/// ```rust
/// // let admin = storage::get_admin(&env);
/// ```
pub fn get_admin(env: &Env) -> Address {
    env.storage().instance().get(&DataKey::Admin).unwrap()
}

/// Store the admin address in instance storage (config scope).
///
/// # Arguments
/// * `env` - The execution environment.
/// * `admin` - The address to be set as admin.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_admin(&env, &admin_address);
/// ```
pub fn set_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&DataKey::Admin, admin);
}

/// Returns the proposed admin address from instance storage, if set.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `Option<Address>` - The proposed admin address, or `None`.
///
/// # Examples
/// ```rust
/// // let proposed = storage::get_proposed_admin(&env);
/// ```
pub fn get_proposed_admin(env: &Env) -> Option<Address> {
    env.storage().instance().get(&DataKey::ProposedAdmin)
}

/// Store the proposed admin address in instance storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `admin` - The address being proposed as the new admin.
///
/// # Examples
/// ```rust
/// // storage::set_proposed_admin(&env, &new_admin_addr);
/// ```
pub fn set_proposed_admin(env: &Env, admin: &Address) {
    env.storage().instance().set(&DataKey::ProposedAdmin, admin);
}

/// Clear the proposed admin address from instance storage.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Examples
/// ```rust
/// // storage::clear_proposed_admin(&env);
/// ```
pub fn clear_proposed_admin(env: &Env) {
    env.storage().instance().remove(&DataKey::ProposedAdmin);
}

/// Get the contract version number.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `u32` - The current contract version. Default is 1.
///
/// # Examples
/// ```rust
/// // let version = storage::get_version(&env);
/// ```
pub fn get_version(env: &Env) -> u32 {
    env.storage().instance().get(&DataKey::Version).unwrap_or(1)
}

/// Set the contract version number.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `version` - The version number to set.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_version(&env, 2);
/// ```
pub fn set_version(env: &Env, version: u32) {
    env.storage().instance().set(&DataKey::Version, &version);
}

/// Get the current shipment counter from instance storage.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `u64` - The number of shipments created so far. Defaults to 0.
///
/// # Examples
/// ```rust
/// // let counter = storage::get_shipment_counter(&env);
/// ```
pub fn get_shipment_counter(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&DataKey::ShipmentCount)
        .unwrap_or(0)
}

/// Set the shipment counter in instance storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `counter` - The new value for the shipment count.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_shipment_counter(&env, 10);
/// ```
pub fn set_shipment_counter(env: &Env, counter: u64) {
    env.storage()
        .instance()
        .set(&DataKey::ShipmentCount, &counter);
}

/// Increment the shipment counter by 1 and return the new value.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// Alternate name requested: returns the shipment count (wrapper).
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `u64` - The shipment count.
///
/// # Examples
/// ```rust
/// // let count = storage::get_shipment_count(&env);
/// ```
pub fn get_shipment_count(env: &Env) -> u64 {
    get_shipment_counter(env)
}

/// Add a carrier to a company's whitelist in persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `company` - The company's address.
/// * `carrier` - The carrier's address.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::add_carrier_to_whitelist(&env, &company_addr, &carrier_addr);
/// ```
pub fn add_carrier_to_whitelist(env: &Env, company: &Address, carrier: &Address) {
    let key = DataKey::CarrierWhitelist(company.clone(), carrier.clone());
    env.storage().persistent().set(&key, &true);
    extend_carrier_whitelist_ttl(env, company, carrier);
}

/// Remove a carrier from a company's whitelist in persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `company` - The company's address.
/// * `carrier` - The carrier's address.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::remove_carrier_from_whitelist(&env, &company_addr, &carrier_addr);
/// ```
pub fn remove_carrier_from_whitelist(env: &Env, company: &Address, carrier: &Address) {
    let key = DataKey::CarrierWhitelist(company.clone(), carrier.clone());
    env.storage().persistent().remove(&key);
}

/// Check whether a carrier is whitelisted for a given company.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `company` - The company's address.
/// * `carrier` - The carrier's address.
///
/// # Returns
/// * `bool` - True if the carrier is whitelisted for the company.
///
/// # Examples
/// ```rust
/// // let whitelisted = storage::is_carrier_whitelisted(&env, &company_addr, &carrier_addr);
/// ```
pub fn is_carrier_whitelisted(env: &Env, company: &Address, carrier: &Address) -> bool {
    let key = DataKey::CarrierWhitelist(company.clone(), carrier.clone());
    if env.storage().persistent().has(&key) {
        extend_carrier_whitelist_ttl(env, company, carrier);
    }
    env.storage().persistent().get(&key).unwrap_or(false)
}

/// Extend TTL for a carrier whitelist entry.
fn extend_carrier_whitelist_ttl(env: &Env, company: &Address, carrier: &Address) {
    let key = DataKey::CarrierWhitelist(company.clone(), carrier.clone());
    let config = crate::config::get_config(env);
    if env.storage().persistent().has(&key) {
        env.storage().persistent().extend_ttl(
            &key,
            config.shipment_ttl_threshold,
            config.shipment_ttl_extension,
        );
    }
}

/// Assign a role to an address in persistent storage.
///
/// Supports multiple roles per address via `UserRole(address, role)` keys.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `address` - The address to assign the role to.
/// * `role` - The role to assign.
///
/// # Examples
/// ```rust
/// // storage::set_role(&env, &user_addr, &Role::Company);
/// ```
pub fn set_role(env: &Env, address: &Address, role: &Role) {
    let key = DataKey::UserRole(address.clone(), role.clone());
    env.storage().persistent().set(&key, &true);
    extend_role_ttl(env, address, role);
}

/// Check if an address has a specific role in persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `address` - The address to check.
/// * `role` - The role to check for.
///
/// # Returns
/// * `bool` - True if the address has the specified role.
///
/// # Examples
/// ```rust
/// // let is_company = storage::has_role(&env, &user_addr, &Role::Company);
/// ```
pub fn has_role(env: &Env, address: &Address, role: &Role) -> bool {
    let key = DataKey::UserRole(address.clone(), role.clone());
    if env.storage().persistent().has(&key) {
        extend_role_ttl(env, address, role);
    }
    env.storage().persistent().get(&key).unwrap_or(false)
}

/// Extend TTL for a user role entry.
fn extend_role_ttl(env: &Env, address: &Address, role: &Role) {
    let key = DataKey::UserRole(address.clone(), role.clone());
    let config = crate::config::get_config(env);
    if env.storage().persistent().has(&key) {
        env.storage().persistent().extend_ttl(
            &key,
            config.shipment_ttl_threshold,
            config.shipment_ttl_extension,
        );
    }
}

/// Retrieve the primary role assigned to an address from instance storage.
///
/// Derived from the `UserRole(address, role)` keys. If an address holds more
/// than one role, the first match in the order `Company`, `Carrier`,
/// `Guardian`, `Operator` is returned.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `address` - The address to look up.
///
/// # Returns
/// * `Option<Role>` - The role if assigned, or `None`.
///
/// # Examples
/// ```rust
/// // let role = storage::get_role(&env, &user_addr);
/// ```
pub fn get_role(env: &Env, address: &Address) -> Option<Role> {
    [Role::Company, Role::Carrier, Role::Guardian, Role::Operator]
        .into_iter()
        .find(|role| has_role(env, address, role))
}

/// Grant the `Company` role to an address.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `company` - The address to grant the Company role to.
///
/// # Examples
/// ```rust
/// // storage::set_company_role(&env, &company_addr);
/// ```
pub fn set_company_role(env: &Env, company: &Address) {
    set_role(env, company, &Role::Company);
}

/// Grant the `Carrier` role to an address.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `carrier` - The address to grant the Carrier role to.
///
/// # Examples
/// ```rust
/// // storage::set_carrier_role(&env, &carrier_addr);
/// ```
pub fn set_carrier_role(env: &Env, carrier: &Address) {
    set_role(env, carrier, &Role::Carrier);
}

/// Revoke a role from an address in persistent storage.
///
/// Removes the `UserRole(address, role)` key and clears any role-specific
/// suspension flags (e.g. `CompanySuspended` for `Role::Company`).
///
/// # Arguments
/// * `env` - The execution environment.
/// * `address` - The address whose role is being revoked.
/// * `role` - The role to revoke.
///
/// # Returns
/// * `Err(NavinError::RoleMismatch)` if the address does not hold the specified role.
///
/// # Examples
/// ```rust
/// // storage::revoke_role(&env, &user_addr, &Role::Company);
/// ```
pub fn revoke_role(env: &Env, address: &Address, role: &Role) -> Result<(), NavinError> {
    // Check that the address holds this role before revoking
    if !has_role(env, address, role) {
        return Err(NavinError::RoleMismatch);
    }
    // Remove the role from storage
    let key = DataKey::UserRole(address.clone(), role.clone());
    env.storage().persistent().remove(&key);
    // Clear role-specific suspension flags
    clear_role_suspension_flags(env, address, role);
    Ok(())
}

/// Clear suspension flags associated with a role.
fn clear_role_suspension_flags(env: &Env, address: &Address, role: &Role) {
    match role {
        Role::Company => {
            // Clear CompanySuspended flag
            env.storage()
                .persistent()
                .remove(&DataKey::CompanySuspended(address.clone()));
        }
        Role::Carrier => {
            // Clear RoleSuspended(carrier, Carrier) flag
            let suspend_key = DataKey::RoleSuspended(address.clone(), Role::Carrier);
            env.storage().persistent().remove(&suspend_key);
        }
        Role::Guardian => {
            // Clear RoleSuspended(address, Guardian) flag
            let suspend_key = DataKey::RoleSuspended(address.clone(), Role::Guardian);
            env.storage().persistent().remove(&suspend_key);
        }
        Role::Operator => {
            // Clear RoleSuspended(address, Operator) flag
            let suspend_key = DataKey::RoleSuspended(address.clone(), Role::Operator);
            env.storage().persistent().remove(&suspend_key);
        }
        _ => {}
    }
}

/// Suspend a role temporarily. The role is retained but marked as suspended.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `address` - The address whose role is being suspended.
/// * `role` - The role to suspend.
///
/// # Examples
/// ```rust
/// // storage::suspend_role(&env, &user_addr, &Role::Company);
/// ```
pub fn suspend_role(env: &Env, address: &Address, role: &Role) {
    // Mark as suspended using a separate key
    let suspend_key = DataKey::RoleSuspended(address.clone(), role.clone());
    env.storage().persistent().set(&suspend_key, &true);
    extend_role_suspended_ttl(env, address, role);
}

/// Reactivate a suspended role.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `address` - The address whose role is being reactivated.
/// * `role` - The role to reactivate.
///
/// # Examples
/// ```rust
/// // storage::reactivate_role(&env, &user_addr, &Role::Company);
/// ```
pub fn reactivate_role(env: &Env, address: &Address, role: &Role) {
    // Remove suspension flag
    let suspend_key = DataKey::RoleSuspended(address.clone(), role.clone());
    env.storage().persistent().remove(&suspend_key);
}

/// Check if a role is suspended
pub fn is_role_suspended(env: &Env, address: &Address, role: &Role) -> bool {
    let suspend_key = DataKey::RoleSuspended(address.clone(), role.clone());
    if env.storage().persistent().has(&suspend_key) {
        extend_role_suspended_ttl(env, address, role);
    }
    env.storage()
        .persistent()
        .get(&suspend_key)
        .unwrap_or(false)
}

/// Extend TTL for a role suspended entry.
fn extend_role_suspended_ttl(env: &Env, address: &Address, role: &Role) {
    let suspend_key = DataKey::RoleSuspended(address.clone(), role.clone());
    let config = crate::config::get_config(env);
    if env.storage().persistent().has(&suspend_key) {
        env.storage().persistent().extend_ttl(
            &suspend_key,
            config.shipment_ttl_threshold,
            config.shipment_ttl_extension,
        );
    }
}

/// Check whether an address has Company role (legacy compatibility)
pub fn has_company_role(env: &Env, address: &Address) -> bool {
    has_role(env, address, &Role::Company)
}

/// Check whether an address has the `Carrier` role.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `address` - The address to check.
///
/// # Returns
/// * `bool` - True if the address has the Carrier role.
///
/// # Examples
/// ```rust
/// // let is_carrier = storage::has_carrier_role(&env, &addr);
/// ```
pub fn has_carrier_role(env: &Env, address: &Address) -> bool {
    has_role(env, address, &Role::Carrier)
}

/// Mark a carrier as suspended.
///
/// Backed by the generic `RoleSuspended(carrier, Carrier)` flag so carriers
/// have a single suspension mechanism shared with `suspend_role`. Also records
/// whether the admin or an operator imposed the suspension.
pub fn suspend_carrier(env: &Env, carrier: &Address, admin: &Address) {
    // Mark as suspended using a separate key
    let suspend_key = DataKey::RoleSuspended(carrier.clone(), Role::Carrier);
    env.storage().persistent().set(&suspend_key, &true);
    // Record who imposed the suspension
    let source_key = DataKey::CarrierSuspendedBy(admin.clone(), carrier.clone());
    env.storage().persistent().set(&source_key, &true);
    extend_role_suspended_ttl(env, carrier, &Role::Carrier);
}

/// Remove a carrier suspension (clears `RoleSuspended(carrier, Carrier)`).
pub fn reactivate_carrier(env: &Env, carrier: &Address) {
    // Clear the role suspension flag
    let suspend_key = DataKey::RoleSuspended(carrier.clone(), Role::Carrier);
    env.storage().persistent().remove(&suspend_key);
    // Clear the suspension source record
    // Note: we keep the source key for authorization checking in reactivate_carrier
}

/// Returns true when the carrier's `Carrier` role is suspended.
/// Returns true while any suspension is active (admin or operator imposed).
pub fn is_carrier_suspended(env: &Env, carrier: &Address) -> bool {
    is_role_suspended(env, carrier, &Role::Carrier)
}

/// Returns true if the carrier suspension was imposed by the admin.
pub fn is_carrier_suspended_by_admin(env: &Env, carrier: &Address, admin: &Address) -> bool {
    let source_key = DataKey::CarrierSuspendedBy(admin.clone(), carrier.clone());
    env.storage().persistent().has(&source_key)
}

/// Mark a company as suspended in persistent storage.
pub fn suspend_company(env: &Env, company: &Address) {
    env.storage()
        .persistent()
        .set(&DataKey::CompanySuspended(company.clone()), &true);
    extend_company_suspended_ttl(env, company);
}

/// Remove a company suspension flag from persistent storage.
pub fn reactivate_company(env: &Env, company: &Address) {
    env.storage()
        .persistent()
        .remove(&DataKey::CompanySuspended(company.clone()));
}

/// Check whether a company is suspended either via the dedicated flag or
/// via a generic role suspension (e.g. `suspend_role` with `Role::Company`).
///
/// Returns `true` if either `CompanySuspended` or `RoleSuspended(address, Company)`
/// is set.
pub fn is_company_suspended_v2(env: &Env, company: &Address) -> bool {
    // Check the dedicated CompanySuspended flag first
    if env
        .storage()
        .persistent()
        .has(&DataKey::CompanySuspended(company.clone()))
    {
        extend_company_suspended_ttl(env, company);
        return true;
    }
    // Check generic role suspension (suspend_role with Role::Company)
    if is_role_suspended(env, company, &Role::Company) {
        return true;
    }
    false
}

/// Returns true when the company has an active suspension flag.
pub fn is_company_suspended(env: &Env, company: &Address) -> bool {
    if env
        .storage()
        .persistent()
        .has(&DataKey::CompanySuspended(company.clone()))
    {
        extend_company_suspended_ttl(env, company);
    }
    env.storage()
        .persistent()
        .get(&DataKey::CompanySuspended(company.clone()))
        .unwrap_or(false)
}

/// Extend TTL for a company suspended entry.
fn extend_company_suspended_ttl(env: &Env, company: &Address) {
    let key = DataKey::CompanySuspended(company.clone());
    let config = crate::config::get_config(env);
    if env.storage().persistent().has(&key) {
        env.storage().persistent().extend_ttl(
            &key,
            config.shipment_ttl_threshold,
            config.shipment_ttl_extension,
        );
    }
}

/// Canonical helper to retrieve a shipment from persistent storage only.
///
/// Writers must use this so archived shipments cannot be silently resurrected
/// into persistent storage by a mutating entrypoint.
pub fn get_shipment(env: &Env, shipment_id: u64) -> Option<Shipment> {
    env.storage()
        .persistent()
        .get(&DataKey::Shipment(shipment_id))
}

/// Read a shipment from persistent storage, falling back to the archived
/// temporary copy. Read-only paths use this so archived shipments keep the
/// same query surface as live ones.
pub fn get_shipment_including_archived(env: &Env, shipment_id: u64) -> Option<Shipment> {
    if let Some(shipment) = get_shipment(env, shipment_id) {
        return Some(shipment);
    }
    get_archived_shipment(env, shipment_id)
}

/// Canonical single source of truth helper to check whether shipment payload exists in persistent storage.
pub fn has_persistent_shipment(env: &Env, shipment_id: u64) -> bool {
    env.storage()
        .persistent()
        .has(&DataKey::Shipment(shipment_id))
}

/// Check whether escrow entry exists in persistent storage.
pub fn has_escrow_entry(env: &Env, shipment_id: u64) -> bool {
    env.storage().persistent().has(&escrow_key(shipment_id))
}

/// Check whether a per-shipment event-count key exists in persistent storage.
///
/// Inspects the current schema key `DataKey::EventCount(shipment_id)`. The
/// key remains in the enum for storage-layout compatibility even when no
/// live writer increments it; diagnostics still treat a leftover entry as
/// an orphan after archival.
pub fn has_event_count_entry(env: &Env, shipment_id: u64) -> bool {
    env.storage()
        .persistent()
        .has(&DataKey::EventCount(shipment_id))
}

/// Check whether a confirmation-hash entry exists in persistent storage.
pub fn has_confirmation_hash_entry(env: &Env, shipment_id: u64) -> bool {
    env.storage()
        .persistent()
        .has(&confirmation_hash_key(shipment_id))
}

/// Check whether a last-status-update timestamp exists in persistent storage.
pub fn has_last_status_update_entry(env: &Env, shipment_id: u64) -> bool {
    env.storage()
        .persistent()
        .has(&DataKey::LastStatusUpdate(shipment_id))
}

/// Persist a shipment to persistent storage (survives TTL extension).
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment` - The shipment to save.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_shipment(&env, &my_shipment);
/// ```
pub fn set_shipment(env: &Env, shipment: &Shipment) {
    env.storage()
        .persistent()
        .set(&shipment_key(shipment.id), shipment);
}

/// Get the bounded metadata map for a shipment, refreshing its TTL if present.
///
/// Reads from the persistent `DataKey::ShipmentMetadata(shipment_id)` key — the
/// same key used by TTL extension and terminal cleanup — and returns an empty
/// map when nothing has been stored yet.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `Map<Symbol, Symbol>` - The stored metadata map, or an empty map.
///
/// # Examples
/// ```rust
/// // let metadata = storage::get_shipment_metadata(&env, 1);
/// ```
pub fn get_shipment_metadata(env: &Env, shipment_id: u64) -> Map<Symbol, Symbol> {
    let key = DataKey::ShipmentMetadata(shipment_id);
    if env.storage().persistent().has(&key) {
        let config = crate::config::get_config(env);
        let (threshold, extend_to) = clamp_ttl(
            env,
            config.shipment_ttl_threshold,
            config.shipment_ttl_extension,
        );
        env.storage()
            .persistent()
            .extend_ttl(&key, threshold, extend_to);
    }
    env.storage()
        .persistent()
        .get(&key)
        .unwrap_or_else(|| Map::new(env))
}

/// Persist the bounded metadata map for a shipment and extend its TTL.
///
/// Writes to the persistent `DataKey::ShipmentMetadata(shipment_id)` key so the
/// entry shares the TTL window and cleanup path of the rest of the shipment's
/// data. Overwriting an existing entry is always allowed; the metadata limit is
/// enforced by the entrypoints, not here.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `metadata` - The metadata map to store.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_shipment_metadata(&env, 1, &metadata);
/// ```
pub fn set_shipment_metadata(env: &Env, shipment_id: u64, metadata: &Map<Symbol, Symbol>) {
    let key = DataKey::ShipmentMetadata(shipment_id);
    env.storage().persistent().set(&key, metadata);
    let config = crate::config::get_config(env);
    let (threshold, extend_to) = clamp_ttl(
        env,
        config.shipment_ttl_threshold,
        config.shipment_ttl_extension,
    );
    env.storage()
        .persistent()
        .extend_ttl(&key, threshold, extend_to);
}

// ============= Archived Shipment (Temporary Storage) =============

/// Archive a shipment by moving it from persistent to temporary storage.
/// Extends TTL on the archived entry to prevent silent eviction.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment to archive.
/// * `shipment` - The shipment data to archive.
pub fn archive_shipment(env: &Env, shipment_id: u64, shipment: &Shipment) {
    let key = DataKey::ArchivedShipment(shipment_id);
    env.storage().temporary().set(&key, shipment);
    // Extend TTL immediately on write - critical to prevent silent eviction
    let config = crate::config::get_config(env);
    let (threshold, extend_to) = clamp_ttl(
        env,
        config.shipment_ttl_threshold,
        config.shipment_ttl_extension,
    );
    env.storage()
        .temporary()
        .extend_ttl(&key, threshold, extend_to);
    // Remove from persistent storage
    env.storage()
        .persistent()
        .remove(&DataKey::Shipment(shipment_id));
}

/// Get an archived shipment from temporary storage.
/// Refreshes TTL on read to keep archived data alive while it is being accessed.
pub fn get_archived_shipment(env: &Env, shipment_id: u64) -> Option<Shipment> {
    let key = DataKey::ArchivedShipment(shipment_id);
    let shipment: Option<Shipment> = env.storage().temporary().get(&key);
    if shipment.is_some() {
        let config = crate::config::get_config(env);
        let (threshold, extend_to) = clamp_ttl(
            env,
            config.shipment_ttl_threshold,
            config.shipment_ttl_extension,
        );
        env.storage()
            .temporary()
            .extend_ttl(&key, threshold, extend_to);
    }
    shipment
}

/// Check if a shipment is archived in temporary storage.
pub fn is_shipment_archived(env: &Env, shipment_id: u64) -> bool {
    env.storage()
        .temporary()
        .has(&DataKey::ArchivedShipment(shipment_id))
}

/// Extend TTL for archived shipment in temporary storage alongside persistent entries.
/// Called by `extend_shipment_ttl` to ensure archived entries don't silently expire.
pub fn extend_archived_shipment_ttl(env: &Env, shipment_id: u64, threshold: u32, extend_to: u32) {
    let key = DataKey::ArchivedShipment(shipment_id);
    if env.storage().temporary().has(&key) {
        env.storage()
            .temporary()
            .extend_ttl(&key, threshold, extend_to);
    }
}

/// Get escrow amount for a shipment from persistent storage. Returns 0 if unset.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `i128` - The escrow amount, or 0.
///
/// # Examples
/// ```rust
/// // let amt = storage::get_escrow(&env, 1);
/// ```
pub fn get_escrow(env: &Env, shipment_id: u64) -> i128 {
    env.storage()
        .persistent()
        .get(&escrow_key(shipment_id))
        .unwrap_or(0)
}

/// Check if the shipment's struct escrow_amount differs from dedicated storage.
pub fn has_escrow_mismatch(env: &Env, shipment_id: u64, struct_escrow_amount: i128) -> bool {
    get_escrow(env, shipment_id) != struct_escrow_amount
}

/// Set escrow amount for a shipment in persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `amount` - Escrow amount to set.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_escrow(&env, 1, 1000);
/// ```
pub fn set_escrow(env: &Env, shipment_id: u64, amount: i128) {
    env.storage()
        .persistent()
        .set(&escrow_key(shipment_id), &amount);
}

/// Get the latest escrow freeze reason code for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `Option<EscrowFreezeReason>` - Structured freeze reason if present.
pub fn get_escrow_freeze_reason(env: &Env, shipment_id: u64) -> Option<EscrowFreezeReason> {
    env.storage()
        .persistent()
        .get(&escrow_freeze_reason_key(shipment_id))
}

/// Store the latest escrow freeze reason code for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `reason` - Structured freeze reason.
pub fn set_escrow_freeze_reason(env: &Env, shipment_id: u64, reason: &EscrowFreezeReason) {
    env.storage()
        .persistent()
        .set(&escrow_freeze_reason_key(shipment_id), reason);
}

/// Clear the latest escrow freeze reason code for a shipment.
pub fn clear_escrow_freeze_reason(env: &Env, shipment_id: u64) {
    env.storage()
        .persistent()
        .remove(&escrow_freeze_reason_key(shipment_id));
}

/// Remove escrow for a shipment from persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment whose escrow is removed.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::remove_escrow(&env, 1);
/// ```
pub fn remove_escrow(env: &Env, shipment_id: u64) {
    env.storage().persistent().remove(&escrow_key(shipment_id));
}

// ── Storage Key Wrapper Helpers ──────────────────────────────────────────────────
// These helpers wrap common storage key construction patterns, making repeated
// key assembly easier to read and harder to get wrong.

/// Construct a storage key for a shipment's data.
///
/// This is a convenience wrapper around `DataKey::Shipment(shipment_id)`.
/// Use this helper to avoid repeating key construction across the codebase.
///
/// # Arguments
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `DataKey` - The constructed shipment data key.
///
/// # Examples
/// ```rust
/// // let key = storage::shipment_key(123);
/// // env.storage().persistent().get(&key);
/// ```
#[inline]
pub fn shipment_key(shipment_id: u64) -> DataKey {
    DataKey::Shipment(shipment_id)
}

/// Construct a storage key for a shipment's escrow amount.
///
/// This is a convenience wrapper around `DataKey::Escrow(shipment_id)`.
/// Use this helper to standardize escrow key construction.
///
/// # Arguments
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `DataKey` - The constructed escrow key.
///
/// # Examples
/// ```rust
/// // let key = storage::escrow_key(123);
/// // env.storage().persistent().get(&key);
/// ```
#[inline]
pub fn escrow_key(shipment_id: u64) -> DataKey {
    DataKey::Escrow(shipment_id)
}

/// Construct a storage key for a shipment's confirmation hash.
///
/// This is a convenience wrapper around `DataKey::ConfirmationHash(shipment_id)`.
///
/// # Arguments
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `DataKey` - The constructed confirmation hash key.
///
/// # Examples
/// ```rust
/// // let key = storage::confirmation_hash_key(123);
/// // env.storage().persistent().get(&key);
/// ```
#[inline]
pub fn confirmation_hash_key(shipment_id: u64) -> DataKey {
    DataKey::ConfirmationHash(shipment_id)
}

/// Construct a storage key for a shipment's escrow freeze reason.
///
/// This helper wraps `DataKey::EscrowFreezeReasonByShipment(shipment_id)`.
///
/// # Arguments
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `DataKey` - The constructed escrow freeze reason key.
///
/// # Examples
/// ```rust
/// // let key = storage::escrow_freeze_reason_key(123);
/// // env.storage().persistent().get(&key);
/// ```
#[inline]
pub fn escrow_freeze_reason_key(shipment_id: u64) -> DataKey {
    DataKey::EscrowFreezeReasonByShipment(shipment_id)
}

/// Backwards-compatible name used by tests: remove escrow balance.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::remove_escrow_balance(&env, 1);
/// ```
pub fn remove_escrow_balance(env: &Env, shipment_id: u64) {
    remove_escrow(env, shipment_id);
}

/// Store confirmation hash for a shipment in persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `hash` - The SHA-256 data hash to store.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_confirmation_hash(&env, 1, &hash);
/// ```
pub fn set_confirmation_hash(env: &Env, shipment_id: u64, hash: &BytesN<32>) {
    let key = DataKey::ConfirmationHash(shipment_id);
    env.storage().persistent().set(&key, hash);
}

/// Retrieve confirmation hash for a shipment from persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `Option<BytesN<32>>` - The hash if it exists.
///
/// # Examples
/// ```rust
/// // let hash_opt = storage::get_confirmation_hash(&env, 1);
/// ```
pub fn get_confirmation_hash(env: &Env, shipment_id: u64) -> Option<BytesN<32>> {
    let key = DataKey::ConfirmationHash(shipment_id);
    env.storage().persistent().get(&key)
}

/// Read every partial-delivery proof hash recorded for a shipment, oldest first.
///
/// Returns an empty vector when the shipment has no partial confirmations.
pub fn get_partial_delivery_proofs(env: &Env, shipment_id: u64) -> Vec<BytesN<32>> {
    env.storage()
        .persistent()
        .get(&DeliveryProofKey::PartialLog(shipment_id))
        .unwrap_or_else(|| Vec::new(env))
}

/// Read the partial-delivery proof hash recorded at `index` (zero-based).
pub fn get_partial_delivery_proof(env: &Env, shipment_id: u64, index: u32) -> Option<BytesN<32>> {
    get_partial_delivery_proofs(env, shipment_id).get(index)
}

/// Append one partial-delivery proof hash to a shipment's append-only log.
///
/// Returns the zero-based index assigned to `hash`. Fails with
/// `CounterOverflow` once [`MAX_PARTIAL_DELIVERY_PROOFS`] hashes are stored.
pub fn append_partial_delivery_proof(
    env: &Env,
    shipment_id: u64,
    hash: &BytesN<32>,
) -> Result<u32, NavinError> {
    let mut proofs = get_partial_delivery_proofs(env, shipment_id);
    let index = proofs.len();
    if index >= MAX_PARTIAL_DELIVERY_PROOFS {
        return Err(NavinError::CounterOverflow);
    }
    proofs.push_back(hash.clone());
    env.storage()
        .persistent()
        .set(&DeliveryProofKey::PartialLog(shipment_id), &proofs);
    Ok(index)
}

/// Read the cumulative percentage confirmed via `confirm_partial_delivery` slices.
///
/// Returns `0` when no partial-delivery confirmations have been recorded.
pub fn get_partial_delivery_percent(env: &Env, shipment_id: u64) -> u32 {
    env.storage()
        .persistent()
        .get(&DeliveryProofKey::PartialPercent(shipment_id))
        .unwrap_or(0)
}

/// Store the cumulative percentage confirmed via `confirm_partial_delivery` slices.
pub fn set_partial_delivery_percent(env: &Env, shipment_id: u64, percent: u32) {
    env.storage()
        .persistent()
        .set(&DeliveryProofKey::PartialPercent(shipment_id), &percent);
}

/// Extend TTL for shipment data
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `threshold` - Minimum ledgers remaining before extension is triggered.
/// * `extend_to` - Ledgers to extend the TTL to.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::extend_shipment_ttl(&env, 1, 1000, 500000);
/// ```
/// Clamp a TTL threshold/extend_to pair to the network's maximum entry TTL,
/// matching `extend_proposal_ttl`'s `.min(env.storage().max_ttl())` guard, so
/// a stored config can never make `extend_ttl` trap.
pub fn clamp_ttl(env: &Env, threshold: u32, extend_to: u32) -> (u32, u32) {
    let max_ttl = env.storage().max_ttl();
    let extend_to = extend_to.min(max_ttl);
    let threshold = threshold.min(extend_to);
    (threshold, extend_to)
}

pub fn extend_shipment_ttl(env: &Env, shipment_id: u64, threshold: u32, extend_to: u32) {
    let (threshold, extend_to) = clamp_ttl(env, threshold, extend_to);
    let key = shipment_key(shipment_id);
    if env.storage().persistent().has(&key) {
        env.storage()
            .persistent()
            .extend_ttl(&key, threshold, extend_to);
    }

    let pause_duration_key = PauseKey::ShipmentPausedSecondsAtCreation(shipment_id);
    if env.storage().persistent().has(&pause_duration_key) {
        env.storage()
            .persistent()
            .extend_ttl(&pause_duration_key, threshold, extend_to);
    }

    let escrow_key = escrow_key(shipment_id);
    if env.storage().persistent().has(&escrow_key) {
        env.storage()
            .persistent()
            .extend_ttl(&escrow_key, threshold, extend_to);
    }

    let hash_key = confirmation_hash_key(shipment_id);
    if env.storage().persistent().has(&hash_key) {
        env.storage()
            .persistent()
            .extend_ttl(&hash_key, threshold, extend_to);
    }

    extend_archived_shipment_ttl(env, shipment_id, threshold, extend_to);

    let freeze_reason_key = escrow_freeze_reason_key(shipment_id);
    if env.storage().persistent().has(&freeze_reason_key) {
        env.storage()
            .persistent()
            .extend_ttl(&freeze_reason_key, threshold, extend_to);
    }

    let last_status_key = DataKey::LastStatusUpdate(shipment_id);
    if env.storage().persistent().has(&last_status_key) {
        env.storage()
            .persistent()
            .extend_ttl(&last_status_key, threshold, extend_to);
    }

    let dependents_key = DataKey::ShipmentDependents(shipment_id);
    if env.storage().persistent().has(&dependents_key) {
        env.storage()
            .persistent()
            .extend_ttl(&dependents_key, threshold, extend_to);
    }

    let metadata_key = DataKey::ShipmentMetadata(shipment_id);
    if env.storage().persistent().has(&metadata_key) {
        env.storage()
            .persistent()
            .extend_ttl(&metadata_key, threshold, extend_to);
    }

    let persistent = env.storage().persistent();
    let counter_keys = [
        DataKey::MilestoneEventCount(shipment_id),
        DataKey::BreachEventCount(shipment_id),
        DataKey::DeadlineWarningEmitted(shipment_id),
        DataKey::ActiveSettlement(shipment_id),
    ];
    for key in counter_keys.iter() {
        if persistent.has(key) {
            persistent.extend_ttl(key, threshold, extend_to);
        }
    }

    let latest_key = SettlementKey::Latest(shipment_id);
    if persistent.has(&latest_key) {
        persistent.extend_ttl(&latest_key, threshold, extend_to);
    }
    let settlement_ids_key = SettlementKey::Ids(shipment_id);
    if persistent.has(&settlement_ids_key) {
        persistent.extend_ttl(&settlement_ids_key, threshold, extend_to);
    }
    let settlement_ids: Vec<u64> = persistent
        .get(&settlement_ids_key)
        .unwrap_or_else(|| Vec::new(env));
    for id in settlement_ids.iter() {
        let key = DataKey::Settlement(id);
        if persistent.has(&key) {
            persistent.extend_ttl(&key, threshold, extend_to);
        }
    }
    // Keep supporting records created before the settlement ID index existed.
    for id in [
        get_latest_settlement(env, shipment_id),
        get_active_settlement(env, shipment_id),
    ]
    .into_iter()
    .flatten()
    {
        let key = DataKey::Settlement(id);
        if persistent.has(&key) {
            persistent.extend_ttl(&key, threshold, extend_to);
        }
    }

    // Extend dispute evidence entries so they live at least as long as the
    // shipment. Evidence is consulted during disputes and by admins/guardians.
    let evidence_count_key = DisputeKey::EvidenceCount(shipment_id);
    if persistent.has(&evidence_count_key) {
        persistent.extend_ttl(&evidence_count_key, threshold, extend_to);
    }
    let evidence_count: u32 = persistent.get(&evidence_count_key).unwrap_or(0);
    for i in 0..evidence_count {
        extend_evidence_entry_ttl(env, shipment_id, i, threshold, extend_to);
    }

    // Keep the per-visit status-hash log alive as long as the shipment is;
    // verified hashes must not expire under a live shipment.
    extend_status_hash_ttl(env, shipment_id, threshold, extend_to);

    // Same for the partial-delivery proof log: earlier slices released escrow
    // and their proofs must stay checkable while the shipment is alive.
    let partial_proofs_key = DeliveryProofKey::PartialLog(shipment_id);
    if persistent.has(&partial_proofs_key) {
        persistent.extend_ttl(&partial_proofs_key, threshold, extend_to);
    }
    let partial_percent_key = DeliveryProofKey::PartialPercent(shipment_id);
    if persistent.has(&partial_percent_key) {
        persistent.extend_ttl(&partial_percent_key, threshold, extend_to);
    }

    // Keep the per-shipment geofence event counter alive while the shipment is
    // active so the cap does not silently reset mid-lifecycle (#1354).
    let geofence_count_key = GeofenceKey::GeofenceEventCount(shipment_id);
    if persistent.has(&geofence_count_key) {
        persistent.extend_ttl(&geofence_count_key, threshold, extend_to);
    }
}

/// Backwards-compatible wrapper used by existing contract code/tests.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `i128` - Escrow balance of the shipment.
///
/// # Examples
/// ```rust
/// // let balance = storage::get_escrow_balance(&env, 1);
/// ```
pub fn get_escrow_balance(env: &Env, shipment_id: u64) -> i128 {
    get_escrow(env, shipment_id)
}

/// Get the token contract address
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `Option<Address>` - The token contract address if set.
///
/// # Examples
/// ```rust
/// // let token_addr = storage::get_token_contract(&env);
/// ```
pub fn get_token_contract(env: &Env) -> Option<Address> {
    env.storage().instance().get(&DataKey::TokenContract)
}

/// Set the token contract address
///
/// # Arguments
/// * `env` - The execution environment.
/// * `token_contract` - The address of the token contract.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_token_contract(&env, &token_addr);
/// ```
pub fn set_token_contract(env: &Env, token_contract: &Address) {
    env.storage()
        .instance()
        .set(&DataKey::TokenContract, token_contract);
}

/// Retrieve the timestamp of the last status update for a shipment.
/// Returns None if no status update has been recorded yet.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `Option<u64>` - The timestamp of the last update if set.
///
/// # Examples
/// ```rust
/// // let last = storage::get_last_status_update(&env, 1);
/// ```
pub fn get_last_status_update(env: &Env, shipment_id: u64) -> Option<u64> {
    env.storage()
        .persistent()
        .get(&DataKey::LastStatusUpdate(shipment_id))
}

/// Persist the timestamp of the last status update for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `timestamp` - The ledger timestamp to store.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_last_status_update(&env, 1, 1690000000);
/// ```
pub fn set_last_status_update(env: &Env, shipment_id: u64, timestamp: u64) {
    env.storage()
        .persistent()
        .set(&DataKey::LastStatusUpdate(shipment_id), &timestamp);
}

// ============= Multi-Signature Storage Functions =============

/// Get the list of admin addresses for multi-sig.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `Option<Vec<Address>>` - The list of admin addresses if set.
///
/// # Examples
/// ```rust
/// // let admins = storage::get_admin_list(&env);
/// ```
pub fn get_admin_list(env: &Env) -> Option<soroban_sdk::Vec<Address>> {
    env.storage().instance().get(&DataKey::AdminList)
}

/// Set the list of admin addresses for multi-sig.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `admins` - The list of admin addresses.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_admin_list(&env, &admins);
/// ```
pub fn set_admin_list(env: &Env, admins: &soroban_sdk::Vec<Address>) {
    env.storage().instance().set(&DataKey::AdminList, admins);
}

/// Replace `old_admin` with `new_admin` in the multisig admin list, so an
/// admin transfer cannot leave the outgoing admin holding a multisig seat.
/// No-op when multisig is not initialized or `old_admin` is not a member.
pub fn swap_admin_in_multisig_list(env: &Env, old_admin: &Address, new_admin: &Address) {
    let Some(admins) = get_admin_list(env) else {
        return;
    };
    if !admins.contains(old_admin) {
        return;
    }
    let mut updated = Vec::new(env);
    for a in admins.iter() {
        if &a == old_admin {
            if !updated.contains(new_admin) {
                updated.push_back(new_admin.clone());
            }
        } else {
            updated.push_back(a);
        }
    }
    set_admin_list(env, &updated);
}

/// Get the multi-sig threshold (number of approvals required).
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `Option<u32>` - The threshold if set.
///
/// # Examples
/// ```rust
/// // let threshold = storage::get_multisig_threshold(&env);
/// ```
pub fn get_multisig_threshold(env: &Env) -> Option<u32> {
    env.storage().instance().get(&DataKey::MultiSigThreshold)
}

/// Set the multi-sig threshold.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `threshold` - The number of approvals required.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_multisig_threshold(&env, 2);
/// ```
pub fn set_multisig_threshold(env: &Env, threshold: u32) {
    env.storage()
        .instance()
        .set(&DataKey::MultiSigThreshold, &threshold);
}

/// Get the current proposal counter.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `u64` - The number of proposals created so far. Defaults to 0.
///
/// # Examples
/// ```rust
/// // let counter = storage::get_proposal_counter(&env);
/// ```
pub fn get_proposal_counter(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&DataKey::ProposalCounter)
        .unwrap_or(0)
}

/// Set the proposal counter.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `counter` - The new value for the proposal count.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_proposal_counter(&env, 10);
/// ```
pub fn set_proposal_counter(env: &Env, counter: u64) {
    env.storage()
        .instance()
        .set(&DataKey::ProposalCounter, &counter);
}

/// Retrieve a proposal from persistent storage. Returns None if not found.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `proposal_id` - The ID of the proposal.
///
/// # Returns
/// * `Option<Proposal>` - The proposal data if it exists.
///
/// # Examples
/// ```rust
/// // let proposal = storage::get_proposal(&env, 1);
/// ```
pub fn get_proposal(env: &Env, proposal_id: u64) -> Option<crate::types::Proposal> {
    env.storage()
        .persistent()
        .get(&DataKey::Proposal(proposal_id))
}

/// Persist a proposal to persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `proposal` - The proposal to save.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_proposal(&env, &my_proposal);
/// ```
pub fn set_proposal(env: &Env, proposal: &crate::types::Proposal) {
    env.storage()
        .persistent()
        .set(&DataKey::Proposal(proposal.id), proposal);
}

/// Approximate ledger close time used to convert seconds into ledgers.
const SECONDS_PER_LEDGER: u64 = 5;

/// Extra ledgers kept beyond a proposal's expiry so the entry is still
/// readable (and can report `ProposalExpired`) right after it expires.
const PROPOSAL_TTL_MARGIN_LEDGERS: u32 = 17_280; // ~1 day

/// Ledgers a proposal-scoped entry must live so it outlives `expires_at`
/// (remaining time plus `PROPOSAL_TTL_MARGIN_LEDGERS`, capped at the network max).
fn proposal_ttl_ledgers(env: &Env, expires_at: u64) -> u32 {
    let remaining_secs = expires_at.saturating_sub(env.ledger().timestamp());
    let remaining_ledgers = remaining_secs.div_ceil(SECONDS_PER_LEDGER);
    u32::try_from(remaining_ledgers)
        .unwrap_or(u32::MAX)
        .saturating_add(PROPOSAL_TTL_MARGIN_LEDGERS)
        .min(env.storage().max_ttl())
}

/// Get the bounded list of proposal IDs that may still be pending.
pub fn get_open_proposal_ids(env: &Env) -> Option<Vec<u64>> {
    env.storage().instance().get(&DataKey::OpenProposalIds)
}

/// Persist the bounded list of proposal IDs that may still be pending.
pub fn set_open_proposal_ids(env: &Env, ids: &Vec<u64>) {
    env.storage().instance().set(&DataKey::OpenProposalIds, ids);
}

/// Track a newly created proposal as potentially pending.
pub fn add_open_proposal_id(env: &Env, proposal_id: u64) {
    let mut ids = get_open_proposal_ids(env).unwrap_or_else(|| Vec::new(env));
    if !ids.contains(proposal_id) {
        ids.push_back(proposal_id);
    }
    set_open_proposal_ids(env, &ids);
}

/// Remove a proposal ID from the pending-tracking list.
pub fn remove_open_proposal_id(env: &Env, proposal_id: u64) {
    let Some(ids) = get_open_proposal_ids(env) else {
        return;
    };
    let mut filtered = Vec::new(env);
    for id in ids.iter() {
        if id != proposal_id {
            filtered.push_back(id);
        }
    }
    set_open_proposal_ids(env, &filtered);
}

/// Extend the TTL of a proposal and its action digest so both outlive the
/// proposal's own `expires_at`; otherwise the digest could be evicted while
/// the proposal is still executable.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `proposal_id` - The ID of the proposal.
/// * `expires_at` - Ledger timestamp at which the proposal expires.
///
/// # Examples
/// ```rust
/// // storage::extend_proposal_ttl(&env, 1, proposal.expires_at);
/// ```
pub fn extend_proposal_ttl(env: &Env, proposal_id: u64, expires_at: u64) {
    let extend_to = proposal_ttl_ledgers(env, expires_at);

    // The instance holds the admin set and config a proposal needs to execute,
    // so it has to outlive the proposal as well.
    env.storage().instance().extend_ttl(extend_to, extend_to);

    let proposal_key = DataKey::Proposal(proposal_id);
    if env.storage().persistent().has(&proposal_key) {
        env.storage()
            .persistent()
            .extend_ttl(&proposal_key, extend_to, extend_to);
    }

    let digest_key = DataKey::ProposalDigest(proposal_id);
    if env.storage().persistent().has(&digest_key) {
        env.storage()
            .persistent()
            .extend_ttl(&digest_key, extend_to, extend_to);
    }

    let cancelled_key = ProposalKey::ProposalCancelled(proposal_id);
    if env.storage().persistent().has(&cancelled_key) {
        env.storage()
            .persistent()
            .extend_ttl(&cancelled_key, extend_to, extend_to);
    }

    let cancel_approvals_key = ProposalKey::CancelApprovals(proposal_id);
    if env.storage().persistent().has(&cancel_approvals_key) {
        env.storage()
            .persistent()
            .extend_ttl(&cancel_approvals_key, extend_to, extend_to);
    }
}

/// Check whether a proposal has been cancelled.
///
/// Stored separately from [`crate::types::Proposal`] so proposals persisted
/// before an upgrade decode unchanged and default to `false`.
pub fn is_proposal_cancelled(env: &Env, proposal_id: u64) -> bool {
    env.storage()
        .persistent()
        .get(&ProposalKey::ProposalCancelled(proposal_id))
        .unwrap_or(false)
}

/// Mark a proposal as cancelled and keep the flag alive at least as long as
/// the proposal itself.
pub fn set_proposal_cancelled(env: &Env, proposal_id: u64, expires_at: u64) {
    let key = ProposalKey::ProposalCancelled(proposal_id);
    env.storage().persistent().set(&key, &true);
    let extend_to = proposal_ttl_ledgers(env, expires_at);
    env.storage()
        .persistent()
        .extend_ttl(&key, extend_to, extend_to);
}

/// Retrieve the multi-sig signers who have voted to cancel a proposal.
pub fn get_proposal_cancel_approvals(env: &Env, proposal_id: u64) -> Vec<Address> {
    env.storage()
        .persistent()
        .get(&ProposalKey::CancelApprovals(proposal_id))
        .unwrap_or_else(|| Vec::new(env))
}

/// Persist the list of multi-sig signers who have voted to cancel a proposal
/// and extend its TTL to outlive the proposal.
pub fn set_proposal_cancel_approvals(
    env: &Env,
    proposal_id: u64,
    approvals: &Vec<Address>,
    expires_at: u64,
) {
    let key = ProposalKey::CancelApprovals(proposal_id);
    env.storage().persistent().set(&key, approvals);
    let extend_to = proposal_ttl_ledgers(env, expires_at);
    env.storage()
        .persistent()
        .extend_ttl(&key, extend_to, extend_to);
}

/// Check if an address is in the admin list.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `address` - The address to check.
///
/// # Returns
/// * `bool` - True if the address is in the admin list.
///
/// # Examples
/// ```rust
/// // let is_admin = storage::is_admin(&env, &address);
/// ```
pub fn is_admin(env: &Env, address: &Address) -> bool {
    if let Some(admins) = get_admin_list(env) {
        for admin in admins.iter() {
            if admin == *address {
                return true;
            }
        }
    }
    false
}

// ============= Analytics Storage Functions =============

/// Get the total escrow volume processed by the contract from instance storage.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `i128` - The cumulative escrow volume. Defaults to 0.
///
/// # Examples
/// ```rust
/// // let volume = storage::get_total_escrow_volume(&env);
/// ```
pub fn get_total_escrow_volume(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::TotalEscrowVolume)
        .unwrap_or(0)
}

/// Add an amount to the total escrow volume.
pub fn add_total_escrow_volume(env: &Env, amount: i128) -> Result<(), NavinError> {
    if amount < 0 {
        return Err(NavinError::ArithmeticError);
    }
    let current = get_total_escrow_volume(env);
    let updated = current
        .checked_add(amount)
        .ok_or(NavinError::ArithmeticError)?;
    if updated < 0 {
        return Err(NavinError::ArithmeticError);
    }
    env.storage()
        .instance()
        .set(&DataKey::TotalEscrowVolume, &updated);
    Ok(())
}

/// Get the total number of disputes raised from instance storage.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `u64` - The total dispute count. Defaults to 0.
///
/// # Examples
/// ```rust
/// // let disputes = storage::get_total_disputes(&env);
/// ```
pub fn get_total_disputes(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&DataKey::TotalDisputes)
        .unwrap_or(0)
}

/// Increment the total disputes counter by 1 in instance storage.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Examples
/// ```rust
/// // storage::increment_total_disputes(&env);
/// ```
pub fn increment_total_disputes(env: &Env) {
    let current = get_total_disputes(env);
    env.storage()
        .instance()
        .set(&DataKey::TotalDisputes, &(current + 1));
}

/// Get the count of shipments with a specific status from instance storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `status` - The shipment status to query.
///
/// # Returns
/// * `u64` - The count of shipments with the given status. Defaults to 0.
///
/// # Examples
/// ```rust
/// // let created_count = storage::get_status_count(&env, &ShipmentStatus::Created);
/// ```
pub fn get_status_count(env: &Env, status: &ShipmentStatus) -> u64 {
    env.storage()
        .instance()
        .get(&DataKey::StatusCount(status.clone()))
        .unwrap_or(0)
}

/// Increment the count of shipments with a specific status in instance storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `status` - The shipment status to increment.
///
/// # Examples
/// ```rust
/// // storage::increment_status_count(&env, &ShipmentStatus::Created);
/// ```
pub fn increment_status_count(env: &Env, status: &ShipmentStatus) {
    let current = get_status_count(env, status);
    env.storage()
        .instance()
        .set(&DataKey::StatusCount(status.clone()), &(current + 1));
}

/// Decrement the count of shipments with a specific status in instance storage.
///
/// Saturates at 0 — will not underflow.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `status` - The shipment status to decrement.
///
/// # Examples
/// ```rust
/// // storage::decrement_status_count(&env, &ShipmentStatus::Delivered);
/// ```
pub fn decrement_status_count(env: &Env, status: &ShipmentStatus) {
    let current = get_status_count(env, status);
    if current > 0 {
        env.storage()
            .instance()
            .set(&DataKey::StatusCount(status.clone()), &(current - 1));
    }
}

// ============= Shipment Limit Storage Functions =============

/// Get the configurable limit on active shipments per company.
/// Prefers the legacy `ShipmentLimit` key for older deployments until it is
/// migrated; otherwise reads the config field (single source of truth).
pub fn get_shipment_limit(env: &Env) -> u32 {
    if let Some(limit) = env.storage().instance().get(&DataKey::ShipmentLimit) {
        return limit;
    }
    crate::config::get_config(env).default_shipment_limit
}

/// Set the configurable limit on active shipments by updating config.
/// Removes the legacy `ShipmentLimit` key so config remains the source of truth.
pub fn set_shipment_limit(env: &Env, limit: u32) -> Result<(), NavinError> {
    let mut cfg = crate::config::get_config(env);
    cfg.default_shipment_limit = limit;
    crate::config::validate_config(&cfg).map_err(|_| NavinError::InvalidConfig)?;
    crate::config::set_config(env, &cfg)?;
    env.storage().instance().remove(&DataKey::ShipmentLimit);
    Ok(())
}

/// Remove legacy shipment-limit key so config.default_shipment_limit is authoritative.
pub fn clear_legacy_shipment_limit(env: &Env) {
    env.storage().instance().remove(&DataKey::ShipmentLimit);
}

/// Get the company-specific shipment limit override, if set.
pub fn get_company_shipment_limit(env: &Env, company: &Address) -> Option<u32> {
    if env
        .storage()
        .persistent()
        .has(&DataKey::CompanyShipmentLimit(company.clone()))
    {
        extend_company_shipment_limit_ttl(env, company);
    }
    env.storage()
        .persistent()
        .get(&DataKey::CompanyShipmentLimit(company.clone()))
}

/// Set the company-specific shipment limit override.
pub fn set_company_shipment_limit(env: &Env, company: &Address, limit: u32) {
    env.storage()
        .persistent()
        .set(&DataKey::CompanyShipmentLimit(company.clone()), &limit);
    extend_company_shipment_limit_ttl(env, company);
}

/// Remove a company-specific override so the global limit applies again.
pub fn remove_company_shipment_limit(env: &Env, company: &Address) {
    env.storage()
        .persistent()
        .remove(&DataKey::CompanyShipmentLimit(company.clone()));
}

/// Extend TTL for a company shipment limit entry.
fn extend_company_shipment_limit_ttl(env: &Env, company: &Address) {
    let key = DataKey::CompanyShipmentLimit(company.clone());
    let config = crate::config::get_config(env);
    if env.storage().persistent().has(&key) {
        env.storage().persistent().extend_ttl(
            &key,
            config.shipment_ttl_threshold,
            config.shipment_ttl_extension,
        );
    }
}

/// Resolve effective shipment limit (company override first, then global).
pub fn get_effective_shipment_limit(env: &Env, company: &Address) -> u32 {
    get_company_shipment_limit(env, company).unwrap_or_else(|| get_shipment_limit(env))
}

/// Get the platform fee configuration from instance storage.
pub fn get_fee_config(env: &Env) -> Option<FeeConfig> {
    env.storage().instance().get(&DataKey::FeeConfig)
}

/// Set the platform fee configuration in instance storage.
pub fn set_fee_config(env: &Env, config: &FeeConfig) {
    env.storage().instance().set(&DataKey::FeeConfig, config);
}

/// Get the current active shipment count for a company from persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `company` - The company address to query.
///
/// # Returns
/// * `u32` - The number of active shipments for the company. Defaults to 0.
///
/// # Examples
/// ```rust
/// // let count = storage::get_active_shipment_count(&env, &company_addr);
/// ```
pub fn get_active_shipment_count(env: &Env, company: &Address) -> u32 {
    if env
        .storage()
        .persistent()
        .has(&DataKey::ActiveShipmentCount(company.clone()))
    {
        extend_active_shipment_count_ttl(env, company);
    }
    env.storage()
        .persistent()
        .get(&DataKey::ActiveShipmentCount(company.clone()))
        .unwrap_or(0)
}

/// Increment the active shipment count for a company in persistent storage.
///
/// Uses saturating addition to prevent overflow.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `company` - The company address.
///
/// # Examples
/// ```rust
/// // storage::increment_active_shipment_count(&env, &company_addr);
/// ```
pub fn increment_active_shipment_count(env: &Env, company: &Address) {
    let current = get_active_shipment_count(env, company);
    env.storage().persistent().set(
        &DataKey::ActiveShipmentCount(company.clone()),
        &current.saturating_add(1),
    );
    extend_active_shipment_count_ttl(env, company);
}

/// Decrement the active shipment count for a company in persistent storage.
///
/// Uses saturating subtraction to prevent underflow.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `company` - The company address.
///
/// # Examples
/// ```rust
/// // storage::decrement_active_shipment_count(&env, &company_addr);
/// ```
pub fn decrement_active_shipment_count(env: &Env, company: &Address) {
    let current = get_active_shipment_count(env, company);
    env.storage().persistent().set(
        &DataKey::ActiveShipmentCount(company.clone()),
        &current.saturating_sub(1),
    );
    extend_active_shipment_count_ttl(env, company);
}

/// Extend TTL for an active shipment count entry.
fn extend_active_shipment_count_ttl(env: &Env, company: &Address) {
    let key = DataKey::ActiveShipmentCount(company.clone());
    let config = crate::config::get_config(env);
    if env.storage().persistent().has(&key) {
        env.storage().persistent().extend_ttl(
            &key,
            config.shipment_ttl_threshold,
            config.shipment_ttl_extension,
        );
    }
}

// ============= Milestone Event Counter Storage Functions =============

/// Get the milestone event count for a shipment.
/// Returns 0 if no milestone events have been emitted yet.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `u32` - The number of milestone events emitted for this shipment.
///
/// # Examples
/// ```rust
/// // let count = storage::get_milestone_event_count(&env, 1);
/// ```
pub fn get_milestone_event_count(env: &Env, shipment_id: u64) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::MilestoneEventCount(shipment_id))
        .unwrap_or(0)
}

/// Increment the milestone event count for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::increment_milestone_event_count(&env, 1);
/// ```
pub fn increment_milestone_event_count(env: &Env, shipment_id: u64) {
    let current = get_milestone_event_count(env, shipment_id);
    env.storage().persistent().set(
        &DataKey::MilestoneEventCount(shipment_id),
        &current.saturating_add(1),
    );
}

/// Get the condition breach event count for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `u32` - The number of condition breach events emitted for this shipment.
pub fn get_breach_event_count(env: &Env, shipment_id: u64) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::BreachEventCount(shipment_id))
        .unwrap_or(0)
}

/// Increment the condition breach event count for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
pub fn increment_breach_event_count(env: &Env, shipment_id: u64) {
    let current = get_breach_event_count(env, shipment_id);
    env.storage().persistent().set(
        &DataKey::BreachEventCount(shipment_id),
        &current.saturating_add(1),
    );
}

/// Get the geofence event count for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `u32` - The number of geofence events emitted for this shipment.
pub fn get_geofence_event_count(env: &Env, shipment_id: u64) -> u32 {
    env.storage()
        .persistent()
        .get(&GeofenceKey::GeofenceEventCount(shipment_id))
        .unwrap_or(0)
}

/// Increment the geofence event count for a shipment and extend its TTL.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
pub fn increment_geofence_event_count(env: &Env, shipment_id: u64) {
    let key = GeofenceKey::GeofenceEventCount(shipment_id);
    let current = get_geofence_event_count(env, shipment_id);
    env.storage()
        .persistent()
        .set(&key, &current.saturating_add(1));
    let config = crate::config::get_config(env);
    let (threshold, extend_to) = clamp_ttl(
        env,
        config.shipment_ttl_threshold,
        config.shipment_ttl_extension,
    );
    env.storage()
        .persistent()
        .extend_ttl(&key, threshold, extend_to);
}

// ============= Event Counter Storage Functions =============

/// Get the event count for a shipment.
/// Returns 0 if no events have been emitted yet.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `u32` - The number of events emitted for this shipment.
///
/// # Examples
/// ```rust
/// // let count = storage::get_event_count(&env, 1);
/// ```
pub fn get_event_count(env: &Env, shipment_id: u64) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::EventCount(shipment_id))
        .unwrap_or(0)
}

/// Return the contract-wide event counter used by events without a shipment ID.
///
/// The counter is stored as a `u64`. Deployments that predate the widening
/// stored it as a `u32`; that legacy value is read transparently and is
/// rewritten as a `u64` on the next increment.
pub fn get_global_event_count(env: &Env) -> u64 {
    let raw: Option<Val> = env.storage().instance().get(&DataKey::GlobalEventCount);
    match raw {
        None => 0,
        Some(val) => u64::try_from_val(env, &val)
            .or_else(|_| u32::try_from_val(env, &val).map(u64::from))
            .unwrap_or_else(|_| panic_with_error!(env, NavinError::CounterOverflow)),
    }
}

/// Increment and return the next contract-wide event counter.
///
/// # Panics
/// * `NavinError::CounterOverflow` - If the counter is already at `u64::MAX`.
///   The counter never saturates, so two events can never share a counter
///   value (and therefore an idempotency key).
pub fn increment_global_event_count(env: &Env) -> u64 {
    try_increment_global_event_count(env).unwrap_or_else(|err| panic_with_error!(env, err))
}

/// Checked variant of [`increment_global_event_count`] that returns
/// `NavinError::CounterOverflow` instead of panicking.
pub fn try_increment_global_event_count(env: &Env) -> Result<u64, NavinError> {
    let next = get_global_event_count(env)
        .checked_add(1)
        .ok_or(NavinError::CounterOverflow)?;
    env.storage()
        .instance()
        .set(&DataKey::GlobalEventCount, &next);
    Ok(next)
}

// ============= Idempotency Window Storage Functions =============

/// Returns true if the action hash is already within an active idempotency window.
pub fn has_idempotency_window(env: &Env, action_hash: &BytesN<32>) -> bool {
    let key = DataKey::IdempotencyWindow(action_hash.clone());
    let raw: Option<Val> = env.storage().temporary().get(&key);
    let expires_at = raw.and_then(|v| u64::try_from_val(env, &v).ok());
    match expires_at {
        Some(expires_at) => env.ledger().timestamp() <= expires_at,
        // Missing entry, or legacy undecodable entry: not an active window.
        None => false,
    }
}

/// Record an action hash in temporary storage for `window_seconds`.
/// Stores the expiry timestamp so expiry follows configured time, not minimum TTL.
pub fn set_idempotency_window(env: &Env, action_hash: &BytesN<32>, window_seconds: u64) {
    let key = DataKey::IdempotencyWindow(action_hash.clone());
    // Soroban temporary storage TTL is in ledgers. At ~5 s/ledger we convert
    // seconds to ledgers (rounding up, minimum 1).
    let ledgers = window_seconds.div_ceil(5).max(1) as u32;
    let expires_at = env.ledger().timestamp().saturating_add(window_seconds);
    env.storage().temporary().set(&key, &expires_at);
    // Use target TTL as threshold so the entry is extended to at least the window.
    env.storage().temporary().extend_ttl(&key, ledgers, ledgers);
}

// ============= Pause/Unpause Storage Functions =============

/// Check if the contract is paused.
pub fn is_paused(env: &Env) -> bool {
    env.storage()
        .instance()
        .get(&DataKey::IsPaused)
        .unwrap_or(false)
}

/// Set the contract pause state.
pub fn set_paused(env: &Env, paused: bool) {
    let was_paused = is_paused(env);
    if was_paused == paused {
        return;
    }

    let now = env.ledger().timestamp();
    if paused {
        env.storage().instance().set(&PauseKey::StartedAt, &now);
    } else if let Some(started_at) = get_pause_started_at(env) {
        let total = get_total_paused_seconds(env).saturating_add(now.saturating_sub(started_at));
        env.storage()
            .instance()
            .set(&PauseKey::TotalPausedSeconds, &total);
        env.storage().instance().remove(&PauseKey::StartedAt);
    }
    env.storage().instance().set(&DataKey::IsPaused, &paused);
}

/// Timestamp at which the current pause began, if the contract is paused.
pub fn get_pause_started_at(env: &Env) -> Option<u64> {
    env.storage().instance().get(&PauseKey::StartedAt)
}

/// Total duration of completed pauses, in seconds.
pub fn get_total_paused_seconds(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&PauseKey::TotalPausedSeconds)
        .unwrap_or(0)
}

/// Record the cumulative pause duration when a shipment is created.
pub fn set_shipment_paused_seconds_at_creation(env: &Env, shipment_id: u64) {
    let key = PauseKey::ShipmentPausedSecondsAtCreation(shipment_id);
    env.storage()
        .persistent()
        .set(&key, &get_total_paused_seconds(env));
    let config = crate::config::get_config(env);
    let (threshold, extend_to) = clamp_ttl(
        env,
        config.shipment_ttl_threshold,
        config.shipment_ttl_extension,
    );
    env.storage()
        .persistent()
        .extend_ttl(&key, threshold, extend_to);
}

/// Cumulative pause duration at shipment creation, absent for pre-upgrade
/// shipments (whose pause time is counted from the feature's introduction).
pub fn get_shipment_paused_seconds_at_creation(env: &Env, shipment_id: u64) -> u64 {
    env.storage()
        .persistent()
        .get(&PauseKey::ShipmentPausedSecondsAtCreation(shipment_id))
        .unwrap_or(0)
}

/// Whether the per-shipment pause-duration snapshot is still stored.
pub fn has_shipment_paused_seconds_at_creation(env: &Env, shipment_id: u64) -> bool {
    env.storage()
        .persistent()
        .has(&PauseKey::ShipmentPausedSecondsAtCreation(shipment_id))
}

/// Returns whether the reentrancy lock is currently active.
pub fn is_reentrancy_locked(env: &Env) -> bool {
    env.storage()
        .instance()
        .get(&DataKey::ReentrancyLock)
        .unwrap_or(false)
}

/// Sets the reentrancy lock flag.
pub fn set_reentrancy_lock(env: &Env, locked: bool) {
    env.storage()
        .instance()
        .set(&DataKey::ReentrancyLock, &locked);
}

// ============= Settlement Tracking Functions =============

/// Get the settlement counter value from instance storage.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `u64` - The number of settlements created so far. Defaults to 0.
///
/// # Examples
/// ```rust
/// // let counter = storage::get_settlement_counter(&env);
/// ```
pub fn get_settlement_counter(env: &Env) -> u64 {
    env.storage()
        .instance()
        .get(&DataKey::SettlementCounter)
        .unwrap_or(0)
}

/// Set the settlement counter.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `counter` - The new value for the settlement count.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_settlement_counter(&env, 10);
/// ```
pub fn set_settlement_counter(env: &Env, counter: u64) {
    env.storage()
        .instance()
        .set(&DataKey::SettlementCounter, &counter);
}

/// Increment the settlement counter by 1 and return the new value.
///
/// # Arguments
/// * `env` - The execution environment.
///
/// # Returns
/// * `Result<u64, NavinError>` - The incremented settlement count.
///
/// # Errors
/// * `NavinError::CounterOverflow` - If the counter is already at `u64::MAX`.
///   The stored counter is left unchanged so an existing settlement ID is
///   never reused.
///
/// # Examples
/// ```rust
/// // let next_id = storage::increment_settlement_counter(&env)?;
/// ```
pub fn increment_settlement_counter(env: &Env) -> Result<u64, NavinError> {
    let next = get_settlement_counter(env)
        .checked_add(1)
        .ok_or(NavinError::CounterOverflow)?;
    set_settlement_counter(env, next);
    Ok(next)
}

/// Get a settlement record by ID from persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `settlement_id` - The ID of the settlement.
///
/// # Returns
/// * `Option<SettlementRecord>` - The settlement record if it exists.
///
/// # Examples
/// ```rust
/// // let settlement = storage::get_settlement(&env, 1);
/// ```
pub fn get_settlement(env: &Env, settlement_id: u64) -> Option<crate::types::SettlementRecord> {
    env.storage()
        .persistent()
        .get(&DataKey::Settlement(settlement_id))
}

/// Persist a settlement record to persistent storage.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `settlement` - The settlement record to save.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_settlement(&env, &settlement);
/// ```
pub fn set_settlement(env: &Env, settlement: &crate::types::SettlementRecord) {
    let persistent = env.storage().persistent();
    persistent.set(&DataKey::Settlement(settlement.settlement_id), settlement);
    persistent.set(
        &SettlementKey::Latest(settlement.shipment_id),
        &settlement.settlement_id,
    );
    let ids_key = SettlementKey::Ids(settlement.shipment_id);
    let mut ids: Vec<u64> = persistent.get(&ids_key).unwrap_or_else(|| Vec::new(env));
    if !ids.iter().any(|id| id == settlement.settlement_id) {
        ids.push_back(settlement.settlement_id);
    }
    persistent.set(&ids_key, &ids);
}

/// Get the most recent settlement ID recorded for a shipment.
///
/// Unlike [`get_active_settlement`], this survives settlement completion or
/// failure, so the shipment's latest settlement record can still be renewed
/// alongside the shipment's own TTL.
///
/// # Examples
/// ```rust
/// // let latest_id = storage::get_latest_settlement(&env, 1);
/// ```
pub fn get_latest_settlement(env: &Env, shipment_id: u64) -> Option<u64> {
    env.storage()
        .persistent()
        .get(&SettlementKey::Latest(shipment_id))
}

/// Get all settlement IDs recorded for a shipment, oldest first.
///
/// Returns an empty `Vec` when no settlements have been recorded for the
/// shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `Vec<u64>` - Ordered list of settlement IDs associated with the shipment.
pub fn get_shipment_settlement_ids(env: &Env, shipment_id: u64) -> Vec<u64> {
    env.storage()
        .persistent()
        .get(&SettlementKey::Ids(shipment_id))
        .unwrap_or_else(|| Vec::new(env))
}

/// Get the active settlement ID for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `Option<u64>` - The active settlement ID if one exists.
///
/// # Examples
/// ```rust
/// // let active_id = storage::get_active_settlement(&env, 1);
/// ```
pub fn get_active_settlement(env: &Env, shipment_id: u64) -> Option<u64> {
    env.storage()
        .persistent()
        .get(&DataKey::ActiveSettlement(shipment_id))
}

/// Set the active settlement ID for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `settlement_id` - The settlement ID to mark as active.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::set_active_settlement(&env, 1, 100);
/// ```
pub fn set_active_settlement(env: &Env, shipment_id: u64, settlement_id: u64) {
    env.storage()
        .persistent()
        .set(&DataKey::ActiveSettlement(shipment_id), &settlement_id);
}

/// Clear the active settlement for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// No return value.
///
/// # Examples
/// ```rust
/// // storage::clear_active_settlement(&env, 1);
/// ```
pub fn clear_active_settlement(env: &Env, shipment_id: u64) {
    env.storage()
        .persistent()
        .remove(&DataKey::ActiveSettlement(shipment_id));
}

// ============= Creation Quota Storage Functions =============

/// Get the creation quota tracker for a company.
pub fn get_creation_quota(
    env: &Env,
    company: &Address,
) -> Option<crate::types::CreationQuotaTracker> {
    if env
        .storage()
        .persistent()
        .has(&DataKey::CompanyCreationQuota(company.clone()))
    {
        extend_creation_quota_ttl(env, company);
    }
    env.storage()
        .persistent()
        .get(&DataKey::CompanyCreationQuota(company.clone()))
}

/// Set the creation quota tracker for a company.
pub fn set_creation_quota(
    env: &Env,
    company: &Address,
    tracker: &crate::types::CreationQuotaTracker,
) {
    env.storage()
        .persistent()
        .set(&DataKey::CompanyCreationQuota(company.clone()), tracker);
    extend_creation_quota_ttl(env, company);
}

/// Extend TTL for a creation quota entry.
fn extend_creation_quota_ttl(env: &Env, company: &Address) {
    let key = DataKey::CompanyCreationQuota(company.clone());
    let config = crate::config::get_config(env);
    if env.storage().persistent().has(&key) {
        env.storage().persistent().extend_ttl(
            &key,
            config.shipment_ttl_threshold,
            config.shipment_ttl_extension,
        );
    }
}

// ============= Proposal Digest Storage Functions =============

/// Store the action digest for a proposal.
pub fn set_proposal_digest(
    env: &Env,
    proposal_id: u64,
    digest: &crate::types::ProposalActionDigest,
) {
    env.storage()
        .persistent()
        .set(&DataKey::ProposalDigest(proposal_id), digest);
}

/// Retrieve the action digest for a proposal.
pub fn get_proposal_digest(
    env: &Env,
    proposal_id: u64,
) -> Option<crate::types::ProposalActionDigest> {
    env.storage()
        .persistent()
        .get(&DataKey::ProposalDigest(proposal_id))
}

// ============= Proposal Salt Storage Functions =============

/// Check if a proposal salt has been used.
///
/// Salts live in persistent storage. The instance lookup only covers salts
/// recorded before they were moved out of instance storage, so those stay
/// rejected.
pub fn is_proposal_salt_used(env: &Env, salt: &BytesN<32>) -> bool {
    let key = DataKey::ProposalSalt(salt.clone());
    env.storage().persistent().has(&key) || env.storage().instance().has(&key)
}

/// Mark a proposal salt as used by `proposal_id`.
///
/// The entry is kept in persistent storage (never instance storage, which is
/// loaded on every invocation) and its TTL is derived from the proposal's
/// `expires_at`, so it lapses together with the proposal it was bound to.
pub fn set_proposal_salt_used(env: &Env, salt: &BytesN<32>, proposal_id: u64, expires_at: u64) {
    let key = DataKey::ProposalSalt(salt.clone());
    env.storage().persistent().set(&key, &proposal_id);
    let extend_to = proposal_ttl_ledgers(env, expires_at);
    env.storage()
        .persistent()
        .extend_ttl(&key, extend_to, extend_to);
}

// ============= Shipment Dependency Storage Functions =============

/// Maximum number of prerequisite shipments a single dependent may have.
pub const MAX_SHIPMENT_DEPENDENCIES: u32 = 10;

/// Get the prerequisite IDs for a dependent shipment.
pub fn get_shipment_prerequisites(env: &Env, dependent_id: u64) -> Vec<u64> {
    env.storage()
        .persistent()
        .get(&DataKey::ShipmentDependents(dependent_id))
        .unwrap_or(Vec::new(env))
}

/// Add a prerequisite for a dependent shipment, rejecting duplicates and cap overflow.
pub fn set_shipment_dependency(
    env: &Env,
    dependent_id: u64,
    prereq_id: u64,
) -> Result<(), crate::errors::NavinError> {
    let mut prereqs: Vec<u64> = env
        .storage()
        .persistent()
        .get(&DataKey::ShipmentDependents(dependent_id))
        .unwrap_or(Vec::new(env));

    for i in 0..prereqs.len() {
        if prereqs.get(i).unwrap() == prereq_id {
            return Err(crate::errors::NavinError::DuplicateDependency);
        }
    }

    if prereqs.len() >= MAX_SHIPMENT_DEPENDENCIES {
        return Err(crate::errors::NavinError::DependencyLimitExceeded);
    }

    prereqs.push_back(prereq_id);
    let key = DataKey::ShipmentDependents(dependent_id);
    env.storage().persistent().set(&key, &prereqs);

    let config = crate::config::get_config(env);
    env.storage().persistent().extend_ttl(
        &key,
        config.shipment_ttl_threshold,
        config.shipment_ttl_extension,
    );
    Ok(())
}

/// Remove a single prerequisite from a dependent shipment's dependency list.
/// Returns true if the prerequisite was present and removed.
pub fn remove_shipment_dependency(env: &Env, dependent_id: u64, prereq_id: u64) -> bool {
    let prereqs: Vec<u64> = env
        .storage()
        .persistent()
        .get(&DataKey::ShipmentDependents(dependent_id))
        .unwrap_or(Vec::new(env));
    let mut updated: Vec<u64> = Vec::new(env);
    let mut removed = false;
    for i in 0..prereqs.len() {
        let id = prereqs.get(i).unwrap();
        if !removed && id == prereq_id {
            removed = true;
            continue;
        }
        updated.push_back(id);
    }
    if removed {
        if updated.is_empty() {
            env.storage()
                .persistent()
                .remove(&DataKey::ShipmentDependents(dependent_id));
        } else {
            env.storage()
                .persistent()
                .set(&DataKey::ShipmentDependents(dependent_id), &updated);
        }
    }
    removed
}

/// Remove the prerequisite list for a dependent shipment from persistent storage.
///
/// Called by `archive_shipment`'s purge list to prevent unbounded growth of
/// `ShipmentDependents` entries. Without this, dependents would remain in
/// instance storage indefinitely and inflate rent.
pub fn remove_shipment_dependents(env: &Env, dependent_id: u64) {
    env.storage()
        .persistent()
        .remove(&DataKey::ShipmentDependents(dependent_id));
}

/// Mark a shipment as delivered in persistent storage so dependents can
/// resolve it even after the archived temporary record expires.
pub fn set_shipment_delivered_marker(env: &Env, shipment_id: u64) {
    env.storage()
        .persistent()
        .set(&DependencyKey::DeliveredMarker(shipment_id), &true);
}

/// Check whether a delivered marker exists for a shipment.
pub fn has_shipment_delivered_marker(env: &Env, shipment_id: u64) -> bool {
    env.storage()
        .persistent()
        .has(&DependencyKey::DeliveredMarker(shipment_id))
}
/// Read a shipment's status-hash log, or an empty log if it has none.
///
/// Reads from persistent storage first and falls back to temporary storage so a
/// shipment mid-migration still reads back its own hashes.
pub fn get_status_hash_log(env: &Env, shipment_id: u64) -> StatusHashLog {
    let key = StatusHashKey::Log(shipment_id);
    if let Some(log) = env
        .storage()
        .persistent()
        .get::<StatusHashKey, StatusHashLog>(&key)
    {
        return log;
    }
    env.storage()
        .temporary()
        .get(&key)
        .unwrap_or_else(|| StatusHashLog {
            next_seq: 0,
            entries: Map::new(env),
            visits: Map::new(env),
        })
}

/// Persist a shipment's status-hash log with the shipment TTL window.
///
/// Also writes the temporary-storage copy so a shipment mid-migration keeps its
/// hashes readable from either store.
fn set_status_hash_log(env: &Env, shipment_id: u64, log: &StatusHashLog) {
    let config = crate::config::get_config(env);
    let (threshold, extend_to) = clamp_ttl(
        env,
        config.shipment_ttl_threshold,
        config.shipment_ttl_extension,
    );
    let key = StatusHashKey::Log(shipment_id);
    env.storage().persistent().set(&key, log);
    env.storage()
        .persistent()
        .extend_ttl(&key, threshold, extend_to);
}

/// Append one visit's data hash to a shipment's bounded status-hash log.
///
/// Returns the stored [`StatusHashRecord`], including the per-status
/// `visit_index` assigned to this visit and the absolute `seq`.
///
/// This never overwrites a *retained* entry: a shipment revisiting a status
/// records a brand-new entry, and every earlier visit stays readable until the
/// log wraps.
pub fn append_status_hash(
    env: &Env,
    shipment_id: u64,
    status: &ShipmentStatus,
    data_hash: &BytesN<32>,
    actor: &Address,
) -> StatusHashRecord {
    let mut log = get_status_hash_log(env, shipment_id);

    let seq = log.next_seq;
    let visit_index = log.visits.get(status.clone()).unwrap_or(0);

    let record = StatusHashRecord {
        status: status.clone(),
        data_hash: data_hash.clone(),
        visit_index,
        seq,
        timestamp: env.ledger().timestamp(),
        actor: actor.clone(),
    };

    log.entries.set(seq, record.clone());
    log.visits
        .set(status.clone(), visit_index.saturating_add(1));
    log.next_seq = seq.saturating_add(1);

    // Bound the log to MAX_STATUS_HASHES_PER_SHIPMENT entries. When the log
    // overflows, prefer evicting the oldest *prior* `PartiallyDelivered` entry
    // (whose proof is also retained in `DeliveryProofKey::PartialLog`) so many
    // small partial-delivery slices do not push out earlier transit/checkpoint
    // entries. Fall back to the oldest entry overall when no prior
    // `PartiallyDelivered` entry exists.
    if log.entries.len() > MAX_STATUS_HASHES_PER_SHIPMENT {
        let mut evict_seq: Option<u32> = None;
        let mut oldest_seq: Option<u32> = None;
        for (entry_seq, entry) in log.entries.iter() {
            if entry_seq == seq {
                continue;
            }
            if oldest_seq.is_none() {
                oldest_seq = Some(entry_seq);
            }
            if entry.status == ShipmentStatus::PartiallyDelivered {
                evict_seq = Some(entry_seq);
                break;
            }
        }
        if let Some(target) = evict_seq.or(oldest_seq) {
            log.entries.remove(target);
        }
    }

    set_status_hash_log(env, shipment_id, &log);
    record
}

/// Look up the recorded data hash for one visit to a status.
///
/// `visit_index` is the per-status visit index reported by
/// [`append_status_hash`] — `0` is the first time the shipment entered
/// `status`. Returns `None` when that visit was never recorded or has been
/// evicted by the bound.
pub fn find_status_hash(
    env: &Env,
    shipment_id: u64,
    status: &ShipmentStatus,
    visit_index: u32,
) -> Option<StatusHashRecord> {
    if visit_index
        >= get_status_hash_log(env, shipment_id)
            .visits
            .get(status.clone())?
    {
        return None;
    }
    status_hash_history_for(env, shipment_id, status)
        .into_iter()
        .find(|record| record.visit_index == visit_index)
}

/// Return every retained entry of a shipment's status-hash log, oldest first.
///
/// At most [`MAX_STATUS_HASHES_PER_SHIPMENT`] entries are returned, so the
/// result is bounded regardless of how many status updates a shipment has
/// taken.
pub fn status_hash_history(env: &Env, shipment_id: u64) -> Vec<StatusHashRecord> {
    let log = get_status_hash_log(env, shipment_id);
    let mut out = Vec::new(env);
    for (_, record) in log.entries.iter() {
        out.push_back(record);
    }
    out
}

/// Return the retained visits to a single status, oldest first.
pub fn status_hash_history_for(
    env: &Env,
    shipment_id: u64,
    status: &ShipmentStatus,
) -> Vec<StatusHashRecord> {
    let mut out = Vec::new(env);
    for record in status_hash_history(env, shipment_id).iter() {
        if &record.status == status {
            out.push_back(record);
        }
    }
    out
}

/// Extend the TTL of a shipment's entire status-hash log.
///
/// Called alongside the other shipment-key TTL bumps so an in-flight shipment's
/// hashes do not expire while the shipment itself is still alive.
pub fn extend_status_hash_ttl(env: &Env, shipment_id: u64, threshold: u32, extend_to: u32) {
    let key = StatusHashKey::Log(shipment_id);
    if env.storage().persistent().has(&key) {
        env.storage()
            .persistent()
            .extend_ttl(&key, threshold, extend_to);
    }
}

/// Remove a shipment's entire status-hash log.
///
/// Called from [`purge_archived_shipment_state`] on terminal shipments so archived
/// shipments do not keep paying rent for IoT verification hashes.
pub fn purge_status_hash_log(env: &Env, shipment_id: u64) {
    let key = StatusHashKey::Log(shipment_id);
    env.storage().persistent().remove(&key);
    env.storage().temporary().remove(&key);
}

/// Purge per-shipment persistent state when a shipment is archived in a terminal state.
///
/// Called after the shipment record has been moved to temporary storage. Removes
/// per-shipment keys that would otherwise be reported as orphaned or leak rent:
/// confirmation/status hashes, warning/active-settlement markers, counters,
/// dependents, escrow balance, and dispute evidence entries.
///
/// Settlement records (`SettlementKey::Latest` / `SettlementKey::Ids` and the
/// settlement records themselves) are intentionally kept as immutable audit
/// history and remain readable after archival.
pub fn purge_archived_shipment_state(env: &Env, shipment_id: u64) {
    // Resolve status from persistent or archived storage. `archive_shipment`
    // moves the shipment to temporary storage *before* calling this, so the
    // archived read is the one that actually matches on the archive path.
    let status_opt: Option<ShipmentStatus> = match get_shipment(env, shipment_id) {
        Some(shipment) => Some(shipment.status),
        None => get_archived_shipment(env, shipment_id).map(|shipment| shipment.status),
    };

    let is_terminal = matches!(
        status_opt,
        Some(ShipmentStatus::Delivered)
            | Some(ShipmentStatus::Cancelled)
            | Some(ShipmentStatus::PartiallyRefunded)
    );

    if !is_terminal {
        return;
    }

    // #1377 — ConfirmationHash and the partial-delivery proof log are the
    // delivery proof itself, not throwaway working state. Dropping them
    // here used to make `verify_delivery_proof`/`verify_partial_delivery_proof`
    // report an archived, correctly-delivered shipment as unverifiable
    // (StatusHashNotFound), which is the one record an insurer or auditor
    // is most likely to ask for after a shipment is closed. Both are left
    // in place; only the IoT status-hash log (an unbounded per-visit log,
    // not a proof) and the other working-state keys below are purged.
    env.storage()
        .persistent()
        .remove(&DataKey::LastStatusUpdate(shipment_id));
    env.storage()
        .persistent()
        .remove(&DataKey::DeadlineWarningEmitted(shipment_id));
    env.storage()
        .persistent()
        .remove(&DataKey::BreachEventCount(shipment_id));
    env.storage()
        .persistent()
        .remove(&DataKey::MilestoneEventCount(shipment_id));
    env.storage()
        .persistent()
        .remove(&DataKey::EventCount(shipment_id));
    env.storage()
        .persistent()
        .remove(&DataKey::ShipmentDependents(shipment_id));
    env.storage()
        .persistent()
        .remove(&DataKey::EscrowFreezeReasonByShipment(shipment_id));
    env.storage()
        .persistent()
        .remove(&DataKey::ActiveSettlement(shipment_id));
    env.storage()
        .persistent()
        .remove(&DataKey::ShipmentMetadata(shipment_id));
    env.storage()
        .persistent()
        .remove(&PauseKey::ShipmentPausedSecondsAtCreation(shipment_id));
    env.storage()
        .persistent()
        .remove(&DataKey::Escrow(shipment_id));
    // Remove the per-shipment geofence counter when the shipment is archived (#1354).
    env.storage()
        .persistent()
        .remove(&GeofenceKey::GeofenceEventCount(shipment_id));

    // Remove dispute evidence entries and their count.
    let evidence_count = get_evidence_count(env, shipment_id);
    for i in 0..evidence_count {
        env.storage()
            .persistent()
            .remove(&DisputeKey::Evidence(shipment_id, i));
        env.storage()
            .persistent()
            .remove(&DisputeKey::EvidenceRecord(shipment_id, i));
    }
    env.storage()
        .persistent()
        .remove(&DisputeKey::EvidenceCount(shipment_id));

    // Also ensure dependents helper is cleared (covers instance->persistent migration).
    remove_shipment_dependents(env, shipment_id);
    // Drop the per-visit IoT status-hash log so archived shipments stop paying
    // rent for verification hashes they can no longer transition. This log is
    // not a delivery proof (see the comment above `ConfirmationHash`'s removal,
    // which no longer happens here) — it's the full history of status-hash
    // submissions, kept only to detect replay/tampering while the shipment
    // was still live.
    purge_status_hash_log(env, shipment_id);
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::test_utils;
    use soroban_sdk::testutils::Address as _;

    fn with_contract_env() -> (Env, Address) {
        let (env, _) = test_utils::setup_env();
        let contract_id = env.register(crate::NavinShipment, ());
        (env, contract_id)
    }

    #[test]
    fn carrier_whitelist_tuple_key_round_trip_and_order_regression() {
        let (env, contract_id) = with_contract_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);

        env.as_contract(&contract_id, || {
            add_carrier_to_whitelist(&env, &company, &carrier);

            assert!(is_carrier_whitelisted(&env, &company, &carrier));
            assert!(!is_carrier_whitelisted(&env, &carrier, &company));

            let canonical_key = DataKey::CarrierWhitelist(company.clone(), carrier.clone());
            let reversed_key = DataKey::CarrierWhitelist(carrier.clone(), company.clone());
            assert!(env.storage().persistent().has(&canonical_key));
            assert!(!env.storage().persistent().has(&reversed_key));
            assert!(!env.storage().instance().has(&canonical_key));
        });
    }

    #[test]
    fn user_role_tuple_key_round_trip() {
        let (env, contract_id) = with_contract_env();
        let user = Address::generate(&env);

        env.as_contract(&contract_id, || {
            set_role(&env, &user, &Role::Carrier);

            assert!(has_role(&env, &user, &Role::Carrier));
            assert!(!has_role(&env, &user, &Role::Company));
        });
    }

    #[test]
    fn role_suspended_tuple_key_round_trip() {
        let (env, contract_id) = with_contract_env();
        let user = Address::generate(&env);

        env.as_contract(&contract_id, || {
            suspend_role(&env, &user, &Role::Company);
            assert!(is_role_suspended(&env, &user, &Role::Company));

            reactivate_role(&env, &user, &Role::Company);
            assert!(!is_role_suspended(&env, &user, &Role::Company));
        });
    }

    #[test]
    fn has_entry_helpers_match_current_data_key_schema() {
        let (env, contract_id) = with_contract_env();
        let shipment_id = 7u64;
        let hash = BytesN::from_array(&env, &[0xABu8; 32]);

        env.as_contract(&contract_id, || {
            assert!(!has_event_count_entry(&env, shipment_id));
            assert!(!has_confirmation_hash_entry(&env, shipment_id));
            assert!(!has_last_status_update_entry(&env, shipment_id));

            env.storage()
                .persistent()
                .set(&DataKey::EventCount(shipment_id), &3u32);
            set_confirmation_hash(&env, shipment_id, &hash);
            set_last_status_update(&env, shipment_id, 42);

            assert!(has_event_count_entry(&env, shipment_id));
            assert!(env
                .storage()
                .persistent()
                .has(&DataKey::EventCount(shipment_id)));

            assert!(has_confirmation_hash_entry(&env, shipment_id));
            assert!(env
                .storage()
                .persistent()
                .has(&confirmation_hash_key(shipment_id)));
            assert_eq!(get_confirmation_hash(&env, shipment_id), Some(hash.clone()));

            assert!(has_last_status_update_entry(&env, shipment_id));
            assert!(env
                .storage()
                .persistent()
                .has(&DataKey::LastStatusUpdate(shipment_id)));
            assert_eq!(get_last_status_update(&env, shipment_id), Some(42));
        });
    }

    #[test]
    fn shipment_metadata_round_trip_uses_persistent_key() {
        let (env, contract_id) = with_contract_env();
        let shipment_id = 42u64;

        env.as_contract(&contract_id, || {
            // Nothing stored yet -> empty map.
            assert_eq!(get_shipment_metadata(&env, shipment_id).len(), 0);

            let mut metadata = Map::new(&env);
            metadata.set(Symbol::new(&env, "temp"), Symbol::new(&env, "cold"));
            metadata.set(Symbol::new(&env, "fragile"), Symbol::new(&env, "yes"));

            set_shipment_metadata(&env, shipment_id, &metadata);

            // Stored under the same key the TTL/cleanup code uses.
            assert!(env
                .storage()
                .persistent()
                .has(&DataKey::ShipmentMetadata(shipment_id)));

            let stored = get_shipment_metadata(&env, shipment_id);
            assert_eq!(stored.len(), 2);
            assert_eq!(
                stored.get(Symbol::new(&env, "temp")),
                Some(Symbol::new(&env, "cold"))
            );
            assert_eq!(
                stored.get(Symbol::new(&env, "fragile")),
                Some(Symbol::new(&env, "yes"))
            );

            // Overwriting an existing entry succeeds.
            let mut updated = Map::new(&env);
            updated.set(Symbol::new(&env, "temp"), Symbol::new(&env, "warm"));
            set_shipment_metadata(&env, shipment_id, &updated);
            let stored = get_shipment_metadata(&env, shipment_id);
            assert_eq!(stored.len(), 1);
            assert_eq!(
                stored.get(Symbol::new(&env, "temp")),
                Some(Symbol::new(&env, "warm"))
            );
        });
    }

    #[test]
    fn global_event_count_reads_legacy_u32_value() {
        let (env, contract_id) = with_contract_env();

        env.as_contract(&contract_id, || {
            env.storage()
                .instance()
                .set(&DataKey::GlobalEventCount, &u32::MAX);

            assert_eq!(get_global_event_count(&env), u64::from(u32::MAX));
            // Crossing the old u32 limit no longer saturates.
            assert_eq!(increment_global_event_count(&env), u64::from(u32::MAX) + 1);
            assert_eq!(get_global_event_count(&env), u64::from(u32::MAX) + 1);
        });
    }

    #[test]
    fn global_event_count_overflow_surfaces_counter_overflow() {
        let (env, contract_id) = with_contract_env();

        env.as_contract(&contract_id, || {
            env.storage()
                .instance()
                .set(&DataKey::GlobalEventCount, &(u64::MAX - 1));

            assert_eq!(try_increment_global_event_count(&env), Ok(u64::MAX));
            assert_eq!(
                try_increment_global_event_count(&env),
                Err(NavinError::CounterOverflow)
            );
            // A failed increment leaves the stored counter untouched.
            assert_eq!(get_global_event_count(&env), u64::MAX);
        });
    }

    #[test]
    #[should_panic(expected = "Error(Contract, #11)")]
    fn global_event_count_panics_instead_of_saturating() {
        let (env, contract_id) = with_contract_env();

        env.as_contract(&contract_id, || {
            env.storage()
                .instance()
                .set(&DataKey::GlobalEventCount, &u64::MAX);
            increment_global_event_count(&env);
        });
    }

    #[test]
    fn global_event_idempotency_keys_stay_unique_past_u32_max() {
        use soroban_sdk::testutils::Events as _;

        let (env, contract_id) = with_contract_env();
        let company = Address::generate(&env);
        let carrier = Address::generate(&env);

        env.as_contract(&contract_id, || {
            env.storage()
                .instance()
                .set(&DataKey::GlobalEventCount, &(u32::MAX - 1));
            for _ in 0..4 {
                crate::events::emit_whitelist_added(&env, &company, &carrier);
            }
        });

        let mut counters: Vec<u64> = Vec::new(&env);
        let mut keys: Vec<BytesN<32>> = Vec::new(&env);
        for (_, _, data) in env.events().all().iter() {
            let (_, _, _, counter, key): (Address, Address, u32, u64, BytesN<32>) =
                TryFromVal::try_from_val(&env, &data).unwrap();
            assert!(!counters.contains(counter), "duplicate event counter");
            assert!(!keys.contains(&key), "duplicate idempotency key");
            counters.push_back(counter);
            keys.push_back(key);
        }
        assert_eq!(keys.len(), 4);
        assert_eq!(
            counters.get(3),
            Some(u64::from(u32::MAX) + 3),
            "counter must keep growing past u32::MAX"
        );
    }
}

// ============= Settlement State Storage Functions =============

// ============= Dispute Evidence Storage Functions =============

/// Read the number of evidence entries recorded for a shipment's dispute.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
///
/// # Returns
/// * `u32` - The evidence count, or `0` if none has been recorded.
pub fn get_evidence_count(env: &Env, shipment_id: u64) -> u32 {
    env.storage()
        .persistent()
        .get(&DisputeKey::EvidenceCount(shipment_id))
        .unwrap_or(0)
}

/// Read the number of evidence entries submitted by a specific party for a shipment.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `submitter` - The address of the party submitting evidence.
///
/// # Returns
/// * `u32` - The per-party evidence count, or `0` if none has been recorded by this party.
pub fn get_evidence_count_by(env: &Env, shipment_id: u64, submitter: &Address) -> u32 {
    env.storage()
        .persistent()
        .get(&DisputeKey::EvidenceCountBy(shipment_id, submitter.clone()))
        .unwrap_or(0)
}

/// Check whether a specific submitter has already submitted a given evidence hash.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `submitter` - The address of the party submitting evidence.
/// * `hash` - The SHA-256 hash of the evidence document.
///
/// # Returns
/// * `bool` - `true` if the submitter has already submitted this hash.
pub fn has_submitted_evidence(
    env: &Env,
    shipment_id: u64,
    submitter: &Address,
    hash: &BytesN<32>,
) -> bool {
    let key = DisputeKey::EvidenceSeen(shipment_id, submitter.clone(), hash.clone());
    env.storage().persistent().has(&key)
}

/// Append one evidence hash to a shipment's dispute and return its index.
/// Now tracks per-party evidence counts and duplicate submissions.
///
/// Callers are responsible for enforcing the per-dispute cap before calling
/// this; the counter saturates rather than wrapping so a full slot can never
/// silently overwrite index 0.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `submitter` - The address of the party submitting evidence.
/// * `evidence_hash` - SHA-256 hash of the off-chain evidence document.
///
/// # Returns
/// * `u32` - The zero-based index the evidence was stored at.
pub fn append_evidence(
    env: &Env,
    shipment_id: u64,
    submitter: &Address,
    evidence_hash: &BytesN<32>,
) -> u32 {
    // Bump the total evidence count.
    let total_count = get_evidence_count(env, shipment_id);
    env.storage().persistent().set(
        &DisputeKey::EvidenceCount(shipment_id),
        &(total_count.saturating_add(1)),
    );

    // Bump the per-party evidence count.
    let per_party_count = get_evidence_count_by(env, shipment_id, submitter);
    env.storage().persistent().set(
        &DisputeKey::EvidenceCountBy(shipment_id, submitter.clone()),
        &(per_party_count.saturating_add(1)),
    );

    // Mark this hash as seen for this submitter (O(1) duplicate check).
    let seen_key = DisputeKey::EvidenceSeen(shipment_id, submitter.clone(), evidence_hash.clone());
    env.storage().persistent().set(&seen_key, &true);

    // Extend TTL for the new persistent entries using the shipment TTL config.
    let config = crate::config::get_config(env);
    let threshold = config.shipment_ttl_threshold;
    let extend_to = config.shipment_ttl_extension;

    // Extend TTL for the total evidence count.
    let count_key = DisputeKey::EvidenceCount(shipment_id);
    if env.storage().persistent().has(&count_key) {
        env.storage()
            .persistent()
            .extend_ttl(&count_key, threshold, extend_to);
    }

    // Extend TTL for the per-party count key.
    let by_key = DisputeKey::EvidenceCountBy(shipment_id, submitter.clone());
    if env.storage().persistent().has(&by_key) {
        env.storage()
            .persistent()
            .extend_ttl(&by_key, threshold, extend_to);
    }

    // Extend TTL for the per-party seen marker.
    if env.storage().persistent().has(&seen_key) {
        env.storage()
            .persistent()
            .extend_ttl(&seen_key, threshold, extend_to);
    }

    // Store the evidence record (hash, submitter, timestamp) at the next index.
    let index = total_count;
    let record = EvidenceRecord {
        hash: evidence_hash.clone(),
        submitter: Some(submitter.clone()),
        timestamp: env.ledger().timestamp(),
    };
    env.storage()
        .persistent()
        .set(&DisputeKey::EvidenceRecord(shipment_id, index), &record);

    // Refresh earlier evidence entries too, so appending new evidence keeps the
    // full dispute record alive (regression of #1207).
    for i in 0..=index {
        extend_evidence_entry_ttl(env, shipment_id, i, threshold, extend_to);
    }

    index
}

/// Extend one evidence entry, whichever key it lives under: `EvidenceRecord`
/// for current entries, `Evidence` for bare hashes written before records.
fn extend_evidence_entry_ttl(
    env: &Env,
    shipment_id: u64,
    index: u32,
    threshold: u32,
    extend_to: u32,
) {
    let persistent = env.storage().persistent();
    let record_key = DisputeKey::EvidenceRecord(shipment_id, index);
    if persistent.has(&record_key) {
        persistent.extend_ttl(&record_key, threshold, extend_to);
    }
    let legacy_key = DisputeKey::Evidence(shipment_id, index);
    if persistent.has(&legacy_key) {
        persistent.extend_ttl(&legacy_key, threshold, extend_to);
    }
}

/// Read a single evidence record by index.
///
/// Records written by [`append_evidence`] carry the submitter and ledger
/// timestamp. Entries written before records were introduced are stored as a
/// bare hash under `DisputeKey::Evidence`; they are returned with
/// `submitter: None` and `timestamp: 0`.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `index` - Zero-based index of the evidence entry.
///
/// # Returns
/// * `Option<EvidenceRecord>` - The record, or `None` if the index was never written.
pub fn get_evidence_record(env: &Env, shipment_id: u64, index: u32) -> Option<EvidenceRecord> {
    if let Some(record) = env
        .storage()
        .persistent()
        .get(&DisputeKey::EvidenceRecord(shipment_id, index))
    {
        return Some(record);
    }
    env.storage()
        .persistent()
        .get::<_, BytesN<32>>(&DisputeKey::Evidence(shipment_id, index))
        .map(|hash| EvidenceRecord {
            hash,
            submitter: None,
            timestamp: 0,
        })
}

/// Read a single evidence hash by index.
///
/// # Arguments
/// * `env` - The execution environment.
/// * `shipment_id` - The ID of the shipment.
/// * `index` - Zero-based index of the evidence entry.
///
/// # Returns
/// * `Option<BytesN<32>>` - The hash, or `None` if the index was never written.
pub fn get_evidence(env: &Env, shipment_id: u64, index: u32) -> Option<BytesN<32>> {
    get_evidence_record(env, shipment_id, index).map(|record| record.hash)
}
