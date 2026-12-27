use soroban_sdk::contracterror;

/// Domain-specific error type for the Navin shipment contract.
///
/// Each variant is assigned a unique `u32` discriminant starting from 1
/// so that the Soroban host can surface the code to clients without ambiguity.
///
/// # Examples
/// ```rust
/// use crate::errors::NavinError;
/// let error = NavinError::ShipmentNotFound;
/// ```
#[contracterror(export = false)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum NavinError {
    /// Contract is already initialized.
    AlreadyInitialized = 1,
    /// Contract has not been initialized.
    NotInitialized = 2,
    /// Caller does not have the required permissions.
    Unauthorized = 3,
    /// Shipment ID doesn't exist.
    ShipmentNotFound = 4,
    /// Invalid state transition for the shipment.
    InvalidStatus = 5,
    /// Provided data hash does not match expectation.
    InvalidHash = 6,
    /// Escrow is locked and cannot be removed/modified.
    EscrowLocked = 7,
    /// Caller doesn't have sufficient funds for escrow deposit.
    InsufficientFunds = 8,
    /// Action cannot be performed on completed shipment (Delivered/Disputed).
    ShipmentAlreadyCompleted = 9,
    /// Invalid timestamp provided (e.g., ETA is in the past).
    InvalidTimestamp = 10,
    /// Counter value overflowed the maximum capacity.
    CounterOverflow = 11,
    //    /// Carrier is not listed in the company's whitelist.
    //    CarrierNotWhitelisted = 12,
    //    /// Carrier is not authorized to perform the action.
    //    CarrierNotAuthorized = 13,
    /// Amount provided is invalid (zero or negative).
    InvalidAmount = 14,
    /// Escrow operation attempted while the reentrancy lock is already active.
    ReentrancyDetected = 15,
    /// Batch creation array exceeds maximum allowed item limit.
    BatchTooLarge = 16,
    /// Shipment input contained invalid parameters (e.g., receiver equals carrier).
    InvalidShipmentInput = 17,
    /// Milestone percentages do not sum to 100%.
    MilestoneSumInvalid = 18,
    /// Attempting to pay a milestone that was already paid.
    MilestoneAlreadyPaid = 19,
    /// Attempted to store more than the allowed maximum metadata entries (5).
    MetadataLimitExceeded = 20,
    /// Status update rejected because the minimum time interval has not elapsed.
    RateLimitExceeded = 21,
    /// Proposal ID doesn't exist.
    ProposalNotFound = 22,
    /// Proposal has already been executed.
    ProposalAlreadyExecuted = 23,
    /// Proposal has expired and can no longer be approved or executed.
    ProposalExpired = 24,
    /// Admin has already approved this proposal.
    AlreadyApproved = 25,
    /// Not enough approvals to execute the proposal.
    InsufficientApprovals = 26,
    /// Caller is not in the admin list.
    NotAnAdmin = 27,
    /// Invalid multi-sig configuration (e.g., threshold > admin count).
    InvalidMultiSigConfig = 28,
    /// Shipment deadline has not yet expired.
    NotExpired = 29,
    /// The company has reached its active shipment limit.
    ShipmentLimitReached = 30,
    /// Invalid configuration parameters provided.
    InvalidConfig = 31,
    /// Admin cannot revoke their own role; use `transfer_admin` instead.
    CannotSelfRevoke = 32,
    /// Carrier account is suspended from carrier action handlers.
    CarrierSuspended = 33,
    /// Force-cancel requires a non-zero reason hash.
    ForceCancelReasonHashMissing = 34,
    /// Arithmetic overflow/underflow encountered during escrow math operations.
    ArithmeticError = 35,
    /// Dispute resolution requires a reason hash.
    DisputeReasonHashMissing = 36,
    /// Company account is suspended from creating or updating shipments.
    CompanySuspended = 37,
    /// Action rejected because the shipment is finalized and locked.
    ShipmentFinalized = 38,
    /// A cross-contract token transfer failed.
    TokenTransferFailed = 39,
    /// A cross-contract token mint failed.
    TokenMintFailed = 40,
    /// Action hash was already processed within the idempotency window.
    DuplicateAction = 41,
    /// Shipment state is unavailable due to archival or expiration.
    ShipmentUnavailable = 42,
    /// Contract is paused; state-changing operations are disabled.
    ContractPaused = 43,
    /// Status hash not found for the given shipment and status.
    StatusHashNotFound = 44,
    /// Data hash verification failed; provided hash does not match stored hash.
    DataHashMismatch = 45,
    /// Circuit breaker is open; token transfers are temporarily disabled.
    CircuitBreakerOpen = 46,
    /// Migration version transition is not allowed (only current + 1 is permitted).
    InvalidMigrationEdge = 47,
    /// Maximum allowed milestone events for a shipment has been reached.
    MilestoneLimitExceeded = 48,
    /// Maximum allowed note events for a shipment has been reached.
    NoteLimitExceeded = 49,
    /// Maximum allowed evidence entries for a dispute has been reached.
    EvidenceLimitExceeded = 50,
    /// Maximum allowed condition breach events for a shipment has been reached.
    BreachLimitExceeded = 51,
    /// Token decimals do not match the expected value (7 for Stellar standard).
    /// Prevents mismatched amount interpretations across different token types.
    InvalidTokenDecimals = 52,
    /// Company has exceeded the shipment creation quota for the current time window.
    CreationQuotaExceeded = 53,
    /// Shipment cannot transition to a delivery state because its prerequisite shipments are not yet completed.
    DependenciesNotMet = 54,
    /// A circular dependency was detected in the shipment prerequisites.
    CircularDependency = 55,
    /// Proposal salt was already used in a prior proposal; replay attack prevented.
    ProposalSaltReused = 56,
    /// Shipment sender, receiver, and carrier addresses must be distinct.
    InvalidShipmentParticipants = 57,
    /// Shipment deadline must be strictly in the future.
    InvalidShipmentDeadline = 58,
    /// Payment milestone list is malformed or contains invalid percentages.
    InvalidPaymentMilestones = 59,
    /// Payment milestone checkpoint names must be unique.
    DuplicatePaymentMilestone = 60,
    /// Shipment token address is invalid.
    InvalidTokenAddress = 61,
    /// Payment milestone checkpoint name has an invalid format.
    InvalidPaymentMilestoneName = 62,
    /// Metadata key and value symbols are identical, which is considered a collision.
    MetadataSymbolCollision = 63,
    /// External integration failed (e.g. backend failed to release token).
    ExternalIntegrationFailed = 64,
    /// The provided symbol is empty or invalid.
    InvalidSymbol = 65,
    /// Note not found or index out of bounds.
    NoteNotFound = 66,
    /// Evidence not found or index out of bounds.
    EvidenceNotFound = 67,
    /// Address already holds the requested role.
    RoleAlreadyAssigned = 68,
    /// Caller attempted to add a carrier to a company's whitelist that
    /// already contains it. The whitelist is set-like; duplicate additions
    /// are rejected with this dedicated error so off-chain monitors can
    /// distinguish a no-op from a real failure without falling back on the
    /// generic `AlreadyInitialized` code.
    CarrierAlreadyWhitelisted = 75,
    /// Caller attempted to remove a carrier from a company's whitelist
    /// that was never whitelisted. This mirrors the symmetric check in
    /// add_carrier_to_whitelist, ensuring removal events are only emitted
    /// for actual removals, not spurious no-ops.
    CarrierNotWhitelisted = 69,
    /// Address is invalid (e.g., zero-address sentinel).
    InvalidAddress = 70,
    // Code 71 is reserved: it belonged to a recovery-limit variant that was
    // never reachable. Reusing it would make clients built against the old
    // codes misreport the new error.
    /// The target of a role-specific revocation does not hold the role
    /// being revoked. Raised instead of silently revoking whatever role the
    /// address happens to have, which previously let `remove_guardian`
    /// strip an unrelated Company role.
    RoleMismatch = 72,
    /// A `Symbol` could not be decoded from its XDR encoding because the
    /// declared content length does not fit the buffer. Returned instead of
    /// panicking on an out-of-range slice.
    InvalidSymbolEncoding = 73,
    /// `init_multisig` was called again while a proposal is still pending.
    /// Re-initialising then would reset the proposal counter and hand a live
    /// proposal's id to a different action. Keep its code distinct from
    /// `RoleMismatch` (72): when the two shared a discriminant, this variant
    /// was silently dropped from the enum.
    MultiSigProposalPending = 74,
    /// Maximum allowed audit log entries has been reached.
    AuditLogLimitExceeded = 76,
    /// The configured NFT contract failed to mint a settlement proof.
    NftMintFailed = 77,
    /// The settlement NFT does not expose a valid `get_admin` or is not
    /// controlled by this shipment contract.
    NftConfigurationFailed = 78,
    /// The requested settlement ID does not exist. Distinct from
    /// `ShipmentNotFound` so integrators can tell a bad settlement ID from a
    /// bad shipment ID.
    SettlementNotFound = 79,
    /// Proposal has been cancelled and can no longer be approved or executed.
    ProposalCancelled = 80,
    /// The dependent shipment already has the maximum number of prerequisites.
    DependencyLimitExceeded = 81,
    /// The prerequisite shipment is already listed for this dependent.
    DuplicateDependency = 82,
    /// A prerequisite shipment ended without delivery (cancelled or partially refunded).
    DependencyNotDelivered = 83,
    /// Maximum allowed geofence events for a shipment has been reached.
    GeofenceLimitExceeded = 84,
}
