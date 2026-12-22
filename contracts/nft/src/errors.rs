use soroban_sdk::contracterror;

/// Errors returned by the Navin proof-of-delivery NFT contract.
///
/// The numeric discriminants are part of the contract interface: they are what
/// an off-chain caller sees as `Error(Contract, #N)`. The values `1..=13` are
/// the original ones and must not be renumbered; variants added later are
/// appended with the next free value.
#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NftError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    NotAdmin = 3,
    TokenDoesNotExist = 4,
    NotOwner = 5,
    TokenAlreadyMinted = 6,
    MintToContract = 7,
    ContractPaused = 8,
    InvalidNameOrSymbol = 9,
    BurnNotApproved = 10,
    ApprovalNotActive = 11,
    Overflow = 12,
    InvalidBatchLength = 13,
    /// The recipient contract refused the token (no `can_receive_nft`, or it
    /// answered `false`).
    TransferNotAllowed = 14,
    /// No admin transfer is pending.
    NoProposedAdmin = 15,
    /// Neither a per-token metadata URI nor a base URI is configured.
    BaseUriNotSet = 16,
    /// A URI passed to `set_base_uri`/`set_token_uri` was empty or exceeded
    /// `MAX_URI_LENGTH`.
    InvalidUri = 17,
    /// Batch input exceeds the maximum supported number of entries.
    BatchTooLarge = 18,
    /// An owner cannot approve themselves as an operator.
    SelfApproval = 19,
    /// An approval expiration ledger is in the past.
    InvalidExpirationLedger = 20,
    /// A transfer cannot send a token to the current owner.
    SameAccount = 21,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_discriminants_are_unchanged() {
        assert_eq!(NftError::AlreadyInitialized as u32, 1);
        assert_eq!(NftError::NotInitialized as u32, 2);
        assert_eq!(NftError::NotAdmin as u32, 3);
        assert_eq!(NftError::TokenDoesNotExist as u32, 4);
        assert_eq!(NftError::NotOwner as u32, 5);
        assert_eq!(NftError::TokenAlreadyMinted as u32, 6);
        assert_eq!(NftError::MintToContract as u32, 7);
        assert_eq!(NftError::ContractPaused as u32, 8);
        assert_eq!(NftError::InvalidNameOrSymbol as u32, 9);
        assert_eq!(NftError::BurnNotApproved as u32, 10);
        assert_eq!(NftError::ApprovalNotActive as u32, 11);
        assert_eq!(NftError::Overflow as u32, 12);
        assert_eq!(NftError::InvalidBatchLength as u32, 13);
        assert_eq!(NftError::TransferNotAllowed as u32, 14);
        assert_eq!(NftError::NoProposedAdmin as u32, 15);
        assert_eq!(NftError::BaseUriNotSet as u32, 16);
        assert_eq!(NftError::InvalidUri as u32, 17);
    }

    #[test]
    fn appended_discriminants_are_stable() {
        assert_eq!(NftError::BatchTooLarge as u32, 18);
        assert_eq!(NftError::SelfApproval as u32, 19);
        assert_eq!(NftError::InvalidExpirationLedger as u32, 20);
        assert_eq!(NftError::SameAccount as u32, 21);
    }
}
