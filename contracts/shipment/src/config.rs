//! # Configuration Module
//!
//! Tuneable contract parameters stored in instance storage, adjustable
//! post-deployment without requiring WASM upgrades.
//!
//! Field-level docs on [`ContractConfig`] list defaults; see
//! [`compute_config_checksum`] for the checksum drift-detection rationale.

use crate::errors::NavinError;
use crate::types::DataKey;
use soroban_sdk::{contracttype, xdr::ToXdr, Address, BytesN, Env, Map, Symbol, TryFromVal, Val};

/// Contract configuration parameters stored in instance storage.
///
/// All fields use sensible defaults that can be overridden by the admin
/// post-deployment via the `update_config` function.
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct ContractConfig {
    /// Minimum ledgers remaining before TTL extension is triggered.
    /// Default: 17,280 ledgers (~1 day at 5s/ledger).
    pub shipment_ttl_threshold: u32,

    /// Number of ledgers to extend TTL by when threshold is reached.
    /// Default: 518,400 ledgers (~30 days at 5s/ledger).
    pub shipment_ttl_extension: u32,

    /// Minimum seconds that must pass between status updates on the same shipment.
    /// Admin is exempt from this restriction.
    /// Default: 60 seconds (~10 ledgers).
    pub min_status_update_interval: u64,

    /// Maximum number of items allowed in batch operations (shipments, milestones).
    /// Default: 10 items per batch.
    pub batch_operation_limit: u32,

    /// Maximum number of metadata key-value pairs per shipment.
    /// Default: 5 entries.
    pub max_metadata_entries: u32,

    /// Default limit on active shipments per company.
    /// Can be overridden per-company via `set_shipment_limit`.
    /// Default: 100 active shipments.
    pub default_shipment_limit: u32,

    /// Minimum number of admins required for multi-sig configuration.
    /// Default: 2 admins.
    pub multisig_min_admins: u32,

    /// Maximum number of admins allowed for multi-sig configuration.
    /// Default: 10 admins.
    pub multisig_max_admins: u32,

    /// Number of seconds before a multi-sig proposal expires.
    /// Default: 604,800 seconds (7 days).
    pub proposal_expiry_seconds: u64,

    /// Grace window (in seconds) added to a shipment's deadline before expiry
    /// logic fires. A caller invoking `check_deadline` must wait until
    /// `ledger_timestamp >= deadline + deadline_grace_seconds`.
    ///
    /// Setting this to 0 (the default) preserves the original behaviour where
    /// expiry triggers the moment the deadline timestamp is reached.
    /// Default: 0 seconds (no grace period).
    pub deadline_grace_seconds: u64,

    /// Lead time (in seconds) before a shipment's deadline when
    /// `check_deadline_warning` may emit a `DeadlineApproaching` notice.
    /// A warning fires once when `now < deadline` and
    /// `now + deadline_warning_seconds >= deadline`.
    ///
    /// This is independent of `deadline_grace_seconds`, which controls how long
    /// after the deadline `check_deadline` may expire the shipment.
    /// Default: 86,400 seconds (24 hours).
    pub deadline_warning_seconds: u64,

    /// Duration (in seconds) for which an action hash is held in temporary
    /// storage to reject duplicate external triggers.
    /// Default: 300 seconds (5 minutes).
    pub idempotency_window_seconds: u64,

    /// When `true`, any `Critical`-severity condition breach reported by a carrier
    /// automatically opens a dispute for that shipment (equivalent to calling
    /// `raise_dispute` with the breach data hash as the reason).
    ///
    /// Has no effect on non-critical breaches or on shipments that are already
    /// `Disputed` or `Cancelled`.
    /// Default: `false` (disabled — existing behavior preserved).
    pub auto_dispute_breach: bool,

    /// Maximum number of milestone events allowed per shipment.
    /// Guards against unbounded milestone list growth that would increase
    /// storage and indexing costs. Must be >= 1 and <= 1000.
    /// Default: 255 milestones per shipment.
    pub max_milestones_per_shipment: u32,

    /// Maximum number of note events allowed per shipment.
    /// Bounds the size of the append-only note log for payload growth control.
    /// Must be >= 1 and <= 1000.
    /// Default: 255 notes per shipment.
    pub max_notes_per_shipment: u32,

    /// Maximum number of evidence hashes allowed per dispute (per shipment).
    /// Evidence entries are stored while a shipment is disputed; this limit
    /// prevents unbounded storage consumption in the dispute window.
    /// Must be >= 1 and <= 1000.
    /// Default: 255 evidence entries per dispute.
    ///
    /// Per-party cap: the total limit is split across the three participating
    /// parties (sender, receiver, carrier) such that each party may submit at
    /// most `(max_evidence_per_dispute / 3).max(1)` entries. The total of all
    /// parties' submissions never exceeds `max_evidence_per_dispute`.
    pub max_evidence_per_dispute: u32,

    /// Maximum number of condition breach events allowed per shipment.
    /// Guards against unbounded breach reporting that would increase execution costs.
    /// Must be >= 1 and <= 1000.
    /// Default: 255 breaches per shipment.
    pub max_breaches_per_shipment: u32,

    /// Maximum number of shipments a company may create within `creation_quota_window_seconds`.
    /// Set to 0 to disable the creation quota (unlimited).
    /// Default: 0 (disabled).
    pub creation_quota_max: u32,

    /// Duration of the creation quota window in seconds.
    /// Only meaningful when `creation_quota_max > 0`.
    /// Default: 3600 (1 hour).
    pub creation_quota_window_seconds: u64,

    /// Master switch for settlement-proof NFT minting (#1225).
    /// When `false`, `mint_settlement_proof` never mints, even if
    /// `settlement_nft_contract_id` is configured: release/refund settlements
    /// complete without touching the NFT contract. When `true`, a proof NFT is
    /// minted after each completed Release/Refund settlement (requires
    /// `settlement_nft_contract_id` to be set).
    /// Default: false (disabled).
    pub auto_mint_nft: bool,

    /// NFT contract used to mint proof NFTs after successful release/refund settlements.
    /// Configure it with `configure_settlement_nft` after deploying the NFT
    /// with this shipment contract as its constructor-supplied admin. `None`
    /// disables settlement proof minting.
    /// Default: None (disabled).
    pub settlement_nft_contract_id: Option<Address>,
}

impl Default for ContractConfig {
    /// Returns the default configuration with production-ready values.
    fn default() -> Self {
        Self {
            shipment_ttl_threshold: 17_280,      // ~1 day
            shipment_ttl_extension: 518_400,     // ~30 days
            min_status_update_interval: 60,      // 60 seconds
            batch_operation_limit: 10,           // 10 items
            max_metadata_entries: 5,             // 5 entries
            default_shipment_limit: 100,         // 100 shipments
            multisig_min_admins: 2,              // 2 admins
            multisig_max_admins: 10,             // 10 admins
            proposal_expiry_seconds: 604_800,    // 7 days
            deadline_grace_seconds: 0,           // no grace period
            deadline_warning_seconds: 86_400,    // 24-hour warning window
            idempotency_window_seconds: 300,     // 5 minutes
            auto_dispute_breach: false,          // disabled by default
            max_milestones_per_shipment: 255,    // 255 milestones
            max_notes_per_shipment: 255,         // 255 notes
            max_evidence_per_dispute: 255,       // 255 evidence entries
            max_breaches_per_shipment: 255,      // 255 breaches
            creation_quota_max: 0,               // disabled by default
            creation_quota_window_seconds: 3600, // 1 hour window
            auto_mint_nft: false,                // disabled by default
            settlement_nft_contract_id: None,
        }
    }
}

/// Retrieve the contract configuration from instance storage.
///
/// If no configuration has been set, returns the default configuration.
/// Decodes field-by-field so configs stored by older contract versions
/// (missing newly added fields) load with defaults for missing fields.
pub fn get_config(env: &Env) -> ContractConfig {
    let raw: Option<Map<Symbol, Val>> = env
        .storage()
        .instance()
        .try_get(&DataKey::ContractConfig)
        .ok()
        .flatten();
    let Some(raw) = raw else {
        return ContractConfig::default();
    };

    let defaults = ContractConfig::default();
    let get_u32 = |name: &str, default: u32| -> u32 {
        raw.get(soroban_sdk::Symbol::new(env, name))
            .and_then(|v| u32::try_from_val(env, &v).ok())
            .unwrap_or(default)
    };
    let get_u64 = |name: &str, default: u64| -> u64 {
        raw.get(soroban_sdk::Symbol::new(env, name))
            .and_then(|v| u64::try_from_val(env, &v).ok())
            .unwrap_or(default)
    };
    let get_bool = |name: &str, default: bool| -> bool {
        raw.get(soroban_sdk::Symbol::new(env, name))
            .and_then(|v| bool::try_from_val(env, &v).ok())
            .unwrap_or(default)
    };
    let get_opt_addr = |name: &str, default: Option<Address>| -> Option<Address> {
        match raw.get(soroban_sdk::Symbol::new(env, name)) {
            Some(v) => Option::<Address>::try_from_val(env, &v).unwrap_or(default),
            None => default,
        }
    };

    ContractConfig {
        shipment_ttl_threshold: get_u32("shipment_ttl_threshold", defaults.shipment_ttl_threshold),
        shipment_ttl_extension: get_u32("shipment_ttl_extension", defaults.shipment_ttl_extension),
        min_status_update_interval: get_u64(
            "min_status_update_interval",
            defaults.min_status_update_interval,
        ),
        batch_operation_limit: get_u32("batch_operation_limit", defaults.batch_operation_limit),
        max_metadata_entries: get_u32("max_metadata_entries", defaults.max_metadata_entries),
        default_shipment_limit: get_u32("default_shipment_limit", defaults.default_shipment_limit),
        multisig_min_admins: get_u32("multisig_min_admins", defaults.multisig_min_admins),
        multisig_max_admins: get_u32("multisig_max_admins", defaults.multisig_max_admins),
        proposal_expiry_seconds: get_u64(
            "proposal_expiry_seconds",
            defaults.proposal_expiry_seconds,
        ),
        deadline_grace_seconds: get_u64("deadline_grace_seconds", defaults.deadline_grace_seconds),
        idempotency_window_seconds: get_u64(
            "idempotency_window_seconds",
            defaults.idempotency_window_seconds,
        ),
        auto_dispute_breach: get_bool("auto_dispute_breach", defaults.auto_dispute_breach),
        max_milestones_per_shipment: get_u32(
            "max_milestones_per_shipment",
            defaults.max_milestones_per_shipment,
        ),
        max_notes_per_shipment: get_u32("max_notes_per_shipment", defaults.max_notes_per_shipment),
        max_evidence_per_dispute: get_u32(
            "max_evidence_per_dispute",
            defaults.max_evidence_per_dispute,
        ),
        max_breaches_per_shipment: get_u32(
            "max_breaches_per_shipment",
            defaults.max_breaches_per_shipment,
        ),
        creation_quota_max: get_u32("creation_quota_max", defaults.creation_quota_max),
        creation_quota_window_seconds: get_u64(
            "creation_quota_window_seconds",
            defaults.creation_quota_window_seconds,
        ),
        auto_mint_nft: get_bool("auto_mint_nft", defaults.auto_mint_nft),
        settlement_nft_contract_id: get_opt_addr(
            "settlement_nft_contract_id",
            defaults.settlement_nft_contract_id,
        ),
    }
}

/// Store the contract configuration in instance storage.
///
/// This function is called during initialization and when the admin
/// updates the configuration via `update_config`. It automatically computes
/// and stores the config checksum for drift detection.
pub fn set_config(env: &Env, config: &ContractConfig) -> Result<(), NavinError> {
    env.storage()
        .instance()
        .set(&DataKey::ContractConfig, config);

    // Automatically compute and store checksum for drift detection
    let checksum = compute_config_checksum(config, env);

    // Reject zero checksums to prevent config validation failures
    let checksum_bytes: [u8; 32] = checksum.to_array();
    if checksum_bytes.iter().all(|&b| b == 0) {
        return Err(NavinError::InvalidConfig);
    }

    set_config_checksum(env, &checksum);
    Ok(())
}

/// Validate configuration parameters to ensure they are within acceptable ranges.
///
/// # Validation Rules
/// - `shipment_ttl_threshold` must be > 0 and <= 1,000,000
/// - `shipment_ttl_extension` must be > 0 and <= 10,000,000
/// - `min_status_update_interval` must be >= 10 and <= 86,400 (1 day)
/// - `batch_operation_limit` must be >= 1 and <= 100
/// - `max_metadata_entries` must be >= 1 and <= 50
/// - `default_shipment_limit` must be >= 1 and <= 10,000
/// - `multisig_min_admins` must be >= 2
/// - `multisig_max_admins` must be >= `multisig_min_admins` and <= 50
/// - `proposal_expiry_seconds` must be >= 3,600 (1 hour) and <= 2,592,000 (30 days)
/// - `idempotency_window_seconds` must be >= 30 and <= 86,400 (1 day)
/// - `creation_quota_max` must be <= 10,000 (0 = disabled)
/// - `creation_quota_window_seconds` must be >= 60 and <= 86,400 (1 day)
pub fn validate_config(config: &ContractConfig) -> Result<(), &'static str> {
    // Validate TTL parameters
    if config.shipment_ttl_threshold == 0 || config.shipment_ttl_threshold > 1_000_000 {
        return Err("shipment_ttl_threshold must be > 0 and <= 1,000,000");
    }

    if config.shipment_ttl_extension == 0 || config.shipment_ttl_extension > 10_000_000 {
        return Err("shipment_ttl_extension must be > 0 and <= 10,000,000");
    }

    // Validate rate limiting
    if config.min_status_update_interval < 10 || config.min_status_update_interval > 86_400 {
        return Err("min_status_update_interval must be >= 10 and <= 86,400");
    }

    // Validate batch limits
    if config.batch_operation_limit == 0 || config.batch_operation_limit > 100 {
        return Err("batch_operation_limit must be >= 1 and <= 100");
    }

    // Validate metadata limits
    if config.max_metadata_entries == 0 || config.max_metadata_entries > 50 {
        return Err("max_metadata_entries must be >= 1 and <= 50");
    }

    // Validate high-frequency event payload size guards
    if config.max_milestones_per_shipment == 0 || config.max_milestones_per_shipment > 1000 {
        return Err("max_milestones_per_shipment must be >= 1 and <= 1000");
    }
    if config.max_notes_per_shipment == 0 || config.max_notes_per_shipment > 1000 {
        return Err("max_notes_per_shipment must be >= 1 and <= 1000");
    }
    if config.max_evidence_per_dispute == 0 || config.max_evidence_per_dispute > 1000 {
        return Err("max_evidence_per_dispute must be >= 1 and <= 1000");
    }
    if config.max_breaches_per_shipment == 0 || config.max_breaches_per_shipment > 1000 {
        return Err("max_breaches_per_shipment must be >= 1 and <= 1000");
    }

    // Validate shipment limits
    if config.default_shipment_limit == 0 || config.default_shipment_limit > 10_000 {
        return Err("default_shipment_limit must be >= 1 and <= 10,000");
    }

    // Validate multi-sig parameters
    if config.multisig_min_admins < 2 {
        return Err("multisig_min_admins must be >= 2");
    }

    if config.multisig_max_admins < config.multisig_min_admins || config.multisig_max_admins > 50 {
        return Err("multisig_max_admins must be >= multisig_min_admins and <= 50");
    }

    // Validate proposal expiry
    if config.proposal_expiry_seconds < 3_600 || config.proposal_expiry_seconds > 2_592_000 {
        return Err("proposal_expiry_seconds must be >= 3,600 and <= 2,592,000");
    }

    // Validate deadline grace period (0 = disabled, max 7 days)
    if config.deadline_grace_seconds > 604_800 {
        return Err("deadline_grace_seconds must be <= 604,800 (7 days)");
    }

    // Validate deadline warning window (must be enabled; min 1 minute, max 7 days)
    if config.deadline_warning_seconds < 60 || config.deadline_warning_seconds > 604_800 {
        return Err("deadline_warning_seconds must be >= 60 and <= 604,800 (7 days)");
    }

    // Validate idempotency window (30 seconds minimum, 1 day maximum)
    if config.idempotency_window_seconds < 30 || config.idempotency_window_seconds > 86_400 {
        return Err("idempotency_window_seconds must be >= 30 and <= 86,400");
    }

    // Validate creation quota cap (0 = disabled; when set, must be <= 10,000)
    if config.creation_quota_max > 10_000 {
        return Err("creation_quota_max must be <= 10,000");
    }

    // Validate creation quota window (must be a sensible duration regardless of
    // whether the quota is currently enabled, to prevent invalid values from
    // silently persisting in config and taking effect if the quota is later turned on)
    if config.creation_quota_window_seconds < 60 || config.creation_quota_window_seconds > 86_400 {
        return Err("creation_quota_window_seconds must be >= 60 and <= 86,400");
    }

    Ok(())
}

/// Compute a deterministic SHA-256 checksum of the config for drift detection.
///
/// This function serializes all config fields in a fixed order and computes
/// their SHA-256 hash. The same config always produces the same checksum,
/// enabling indexers and operators to detect unintended config drift.
///
/// # Serialization Order
/// Fields are serialized in declaration order (top-to-bottom in the struct):
/// 1. shipment_ttl_threshold (u32, 4 bytes, big-endian)
/// 2. shipment_ttl_extension (u32, 4 bytes, big-endian)
/// 3. min_status_update_interval (u64, 8 bytes, big-endian)
/// 4. batch_operation_limit (u32, 4 bytes, big-endian)
/// 5. max_metadata_entries (u32, 4 bytes, big-endian)
/// 6. default_shipment_limit (u32, 4 bytes, big-endian)
/// 7. multisig_min_admins (u32, 4 bytes, big-endian)
/// 8. multisig_max_admins (u32, 4 bytes, big-endian)
/// 9. proposal_expiry_seconds (u64, 8 bytes, big-endian)
/// 10. deadline_grace_seconds (u64, 8 bytes, big-endian)
/// 11. deadline_warning_seconds (u64, 8 bytes, big-endian)
/// 12. idempotency_window_seconds (u64, 8 bytes, big-endian)
/// 13. auto_dispute_breach (bool, 1 byte: 1 = true, 0 = false)
/// 14. max_milestones_per_shipment (u32, 4 bytes, big-endian)
/// 15. max_notes_per_shipment (u32, 4 bytes, big-endian)
/// 16. max_evidence_per_dispute (u32, 4 bytes, big-endian)
/// 17. max_breaches_per_shipment (u32, 4 bytes, big-endian)
/// 18. creation_quota_max (u32, 4 bytes, big-endian)
/// 19. creation_quota_window_seconds (u64, 8 bytes, big-endian)
/// 20. auto_mint_nft (bool, 1 byte: 1 = true, 0 = false)
/// 21. settlement_nft_contract_id (presence byte + SHA-256 of address XDR, 33 bytes)
///
/// Total: 131 bytes serialized, hashed to a 32-byte SHA-256 digest.
///
/// Every field is serialized exactly once, in `ContractConfig` declaration
/// order, so adding a field without extending the buffer here is caught by
/// the `debug_assert` in `compute_config_checksum`.
pub fn compute_config_checksum(config: &ContractConfig, env: &Env) -> BytesN<32> {
    // Serialize every ContractConfig field exactly once, in declaration
    // order, big-endian. The buffer size is the exact serialized length;
    // `debug_assert` catches any drift between the two at test time instead
    // of panicking inside a contract call at runtime.
    //
    // Layout (131 bytes):
    //   u32 shipment_ttl_threshold        4
    //   u32 shipment_ttl_extension        4
    //   u64 min_status_update_interval    8
    //   u32 batch_operation_limit         4
    //   u32 max_metadata_entries          4
    //   u32 default_shipment_limit        4
    //   u32 multisig_min_admins           4
    //   u32 multisig_max_admins           4
    //   u64 proposal_expiry_seconds       8
    //   u64 deadline_grace_seconds        8
    //   u64 deadline_warning_seconds      8
    //   u64 idempotency_window_seconds    8
    //   bool auto_dispute_breach          1
    //   u32 max_milestones_per_shipment   4
    //   u32 max_notes_per_shipment        4
    //   u32 max_evidence_per_dispute      4
    //   u32 max_breaches_per_shipment     4
    //   u32 creation_quota_max            4
    //   u64 creation_quota_window_seconds 8
    //   bool auto_mint_nft                1
    //   Option<Address> settlement_nft_contract_id 33
    let mut bytes: [u8; 131] = [0; 131];
    let mut offset = 0;

    macro_rules! put_u32 {
        ($value:expr) => {
            bytes[offset..offset + 4].copy_from_slice(&$value.to_be_bytes());
            offset += 4;
        };
    }
    macro_rules! put_u64 {
        ($value:expr) => {
            bytes[offset..offset + 8].copy_from_slice(&$value.to_be_bytes());
            offset += 8;
        };
    }
    macro_rules! put_bool {
        ($value:expr) => {
            bytes[offset] = u8::from($value);
            offset += 1;
        };
    }

    put_u32!(config.shipment_ttl_threshold);
    put_u32!(config.shipment_ttl_extension);
    put_u64!(config.min_status_update_interval);
    put_u32!(config.batch_operation_limit);
    put_u32!(config.max_metadata_entries);
    put_u32!(config.default_shipment_limit);
    put_u32!(config.multisig_min_admins);
    put_u32!(config.multisig_max_admins);
    put_u64!(config.proposal_expiry_seconds);
    put_u64!(config.deadline_grace_seconds);
    put_u64!(config.deadline_warning_seconds);
    put_u64!(config.idempotency_window_seconds);
    put_bool!(config.auto_dispute_breach);
    put_u32!(config.max_milestones_per_shipment);
    put_u32!(config.max_notes_per_shipment);
    put_u32!(config.max_evidence_per_dispute);
    put_u32!(config.max_breaches_per_shipment);
    put_u32!(config.creation_quota_max);
    put_u64!(config.creation_quota_window_seconds);
    put_bool!(config.auto_mint_nft);
    if let Some(nft_contract) = &config.settlement_nft_contract_id {
        bytes[offset] = 1;
        offset += 1;
        let address_hash = env.crypto().sha256(&nft_contract.to_xdr(env));
        bytes[offset..offset + 32].copy_from_slice(&address_hash.to_array());
        offset += 32;
    } else {
        offset += 33;
    }

    debug_assert_eq!(
        offset,
        bytes.len(),
        "config checksum layout drifted from the serialized length"
    );

    // Compute SHA-256 hash and convert to BytesN<32>
    let hash = env
        .crypto()
        .sha256(&soroban_sdk::Bytes::from_slice(env, &bytes));
    BytesN::from_array(env, &hash.to_array())
}

/// Returns the stored config checksum, or `None` if not set.
pub fn get_config_checksum(env: &Env) -> Option<BytesN<32>> {
    env.storage().instance().get(&DataKey::ConfigChecksum)
}

/// Stores the config checksum so indexers can detect drift.
pub fn set_config_checksum(env: &Env, checksum: &BytesN<32>) {
    env.storage()
        .instance()
        .set(&DataKey::ConfigChecksum, checksum);
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_default_config_is_valid() {
        let config = ContractConfig::default();
        assert!(validate_config(&config).is_ok());
    }

    #[test]
    fn test_validate_ttl_threshold() {
        // Invalid: zero
        let config = ContractConfig {
            shipment_ttl_threshold: 0,
            ..Default::default()
        };
        assert!(validate_config(&config).is_err());

        // Invalid: too large
        let config = ContractConfig {
            shipment_ttl_threshold: 1_000_001,
            ..Default::default()
        };
        assert!(validate_config(&config).is_err());

        // Valid
        let config = ContractConfig {
            shipment_ttl_threshold: 50_000,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());
    }

    #[test]
    fn test_validate_batch_limit() {
        // Invalid: zero
        let config = ContractConfig {
            batch_operation_limit: 0,
            ..Default::default()
        };
        assert!(validate_config(&config).is_err());

        // Invalid: too large
        let config = ContractConfig {
            batch_operation_limit: 101,
            ..Default::default()
        };
        assert!(validate_config(&config).is_err());

        // Valid
        let config = ContractConfig {
            batch_operation_limit: 50,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());
    }

    #[test]
    fn test_validate_multisig_admins() {
        // Invalid: min < 2
        let config = ContractConfig {
            multisig_min_admins: 1,
            ..Default::default()
        };
        assert!(validate_config(&config).is_err());

        // Invalid: max < min
        let config = ContractConfig {
            multisig_min_admins: 5,
            multisig_max_admins: 4,
            ..Default::default()
        };
        assert!(validate_config(&config).is_err());

        // Valid
        let config = ContractConfig {
            multisig_min_admins: 3,
            multisig_max_admins: 7,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());
    }

    #[test]
    fn test_validate_deadline_grace_seconds() {
        // Valid: 0 (disabled)
        let config = ContractConfig {
            deadline_grace_seconds: 0,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());

        // Valid: exactly 7 days
        let config = ContractConfig {
            deadline_grace_seconds: 604_800,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());

        // Invalid: exceeds 7-day cap
        let config = ContractConfig {
            deadline_grace_seconds: 604_801,
            ..Default::default()
        };
        assert!(validate_config(&config).is_err());
    }

    #[test]
    fn test_validate_idempotency_window_seconds() {
        // Invalid: zero
        let config = ContractConfig {
            idempotency_window_seconds: 0,
            ..Default::default()
        };
        assert_eq!(
            validate_config(&config),
            Err("idempotency_window_seconds must be >= 30 and <= 86,400")
        );

        // Invalid: one below minimum (29 seconds)
        let config = ContractConfig {
            idempotency_window_seconds: 29,
            ..Default::default()
        };
        assert_eq!(
            validate_config(&config),
            Err("idempotency_window_seconds must be >= 30 and <= 86,400")
        );

        // Invalid: one above maximum (86,401 seconds)
        let config = ContractConfig {
            idempotency_window_seconds: 86_401,
            ..Default::default()
        };
        assert_eq!(
            validate_config(&config),
            Err("idempotency_window_seconds must be >= 30 and <= 86,400")
        );

        // Valid: minimum boundary (30 seconds)
        let config = ContractConfig {
            idempotency_window_seconds: 30,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());

        // Valid: maximum boundary (86,400 seconds = 1 day)
        let config = ContractConfig {
            idempotency_window_seconds: 86_400,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());

        // Valid: default value (300 seconds = 5 minutes)
        let config = ContractConfig {
            idempotency_window_seconds: 300,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());
    }

    #[test]
    fn test_validate_creation_quota_max() {
        // Valid: 0 (quota disabled)
        let config = ContractConfig {
            creation_quota_max: 0,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());

        // Valid: maximum boundary (10,000)
        let config = ContractConfig {
            creation_quota_max: 10_000,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());

        // Valid: mid-range value
        let config = ContractConfig {
            creation_quota_max: 100,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());

        // Invalid: one above maximum (10,001)
        let config = ContractConfig {
            creation_quota_max: 10_001,
            ..Default::default()
        };
        assert_eq!(
            validate_config(&config),
            Err("creation_quota_max must be <= 10,000")
        );

        // Invalid: absurd value
        let config = ContractConfig {
            creation_quota_max: u32::MAX,
            ..Default::default()
        };
        assert!(validate_config(&config).is_err());
    }

    #[test]
    fn test_validate_creation_quota_window_seconds() {
        // Invalid: zero
        let config = ContractConfig {
            creation_quota_window_seconds: 0,
            auto_mint_nft: false,
            ..Default::default()
        };
        assert_eq!(
            validate_config(&config),
            Err("creation_quota_window_seconds must be >= 60 and <= 86,400")
        );

        // Invalid: one below minimum (59 seconds)
        let config = ContractConfig {
            creation_quota_window_seconds: 59,
            auto_mint_nft: false,
            ..Default::default()
        };
        assert_eq!(
            validate_config(&config),
            Err("creation_quota_window_seconds must be >= 60 and <= 86,400")
        );

        // Invalid: one above maximum (86,401 seconds)
        let config = ContractConfig {
            creation_quota_window_seconds: 86_401,
            auto_mint_nft: false,
            ..Default::default()
        };
        assert_eq!(
            validate_config(&config),
            Err("creation_quota_window_seconds must be >= 60 and <= 86,400")
        );

        // Valid: minimum boundary (60 seconds)
        let config = ContractConfig {
            creation_quota_window_seconds: 60,
            auto_mint_nft: false,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());

        // Valid: maximum boundary (86,400 seconds = 1 day)
        let config = ContractConfig {
            creation_quota_window_seconds: 86_400,
            auto_mint_nft: false,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());

        // Valid: default value (3,600 seconds = 1 hour)
        let config = ContractConfig {
            creation_quota_window_seconds: 3_600,
            auto_mint_nft: false,
            ..Default::default()
        };
        assert!(validate_config(&config).is_ok());
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Checksum Tests — Deterministic Config Drift Detection
    // ─────────────────────────────────────────────────────────────────────────

    #[test]
    fn test_checksum_deterministic_same_config() {
        // Same config must always produce the same checksum
        let env = Env::default();
        let config = ContractConfig::default();
        let checksum1 = compute_config_checksum(&config, &env);
        let checksum2 = compute_config_checksum(&config, &env);
        assert_eq!(
            checksum1, checksum2,
            "Same config must produce identical checksums"
        );
    }

    #[test]
    fn test_checksum_changes_with_settlement_nft_contract() {
        let env = Env::default();
        let mut config = ContractConfig::default();
        let original = compute_config_checksum(&config, &env);
        config.settlement_nft_contract_id = Some(soroban_sdk::Address::generate(&env));
        assert_ne!(original, compute_config_checksum(&config, &env));
    }

    #[test]
    fn test_checksum_changes_on_field_modification() {
        // Modifying any field must change the checksum
        let env = Env::default();
        let config_original = ContractConfig::default();
        let checksum_original = compute_config_checksum(&config_original, &env);

        // Test each field independently
        let mut config = config_original.clone();
        config.shipment_ttl_threshold = 20_000;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing shipment_ttl_threshold must change checksum"
        );

        let mut config = config_original.clone();
        config.shipment_ttl_extension = 600_000;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing shipment_ttl_extension must change checksum"
        );

        let mut config = config_original.clone();
        config.min_status_update_interval = 120;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing min_status_update_interval must change checksum"
        );

        let mut config = config_original.clone();
        config.batch_operation_limit = 20;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing batch_operation_limit must change checksum"
        );

        let mut config = config_original.clone();
        config.max_metadata_entries = 10;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing max_metadata_entries must change checksum"
        );

        let mut config = config_original.clone();
        config.default_shipment_limit = 200;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing default_shipment_limit must change checksum"
        );

        let mut config = config_original.clone();
        config.multisig_min_admins = 3;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing multisig_min_admins must change checksum"
        );

        let mut config = config_original.clone();
        config.multisig_max_admins = 15;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing multisig_max_admins must change checksum"
        );

        let mut config = config_original.clone();
        config.proposal_expiry_seconds = 1_209_600; // 14 days
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing proposal_expiry_seconds must change checksum"
        );

        let mut config = config_original.clone();
        config.deadline_grace_seconds = 86_400; // 1 day
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing deadline_grace_seconds must change checksum"
        );

        let mut config = config_original.clone();
        config.auto_dispute_breach = true;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing auto_dispute_breach must change checksum"
        );

        let mut config = config_original.clone();
        config.max_milestones_per_shipment = 100;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing max_milestones_per_shipment must change checksum"
        );

        let mut config = config_original.clone();
        config.max_notes_per_shipment = 100;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing max_notes_per_shipment must change checksum"
        );

        let mut config = config_original.clone();
        config.max_evidence_per_dispute = 100;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing max_evidence_per_dispute must change checksum"
        );

        let mut config = config_original.clone();
        config.max_breaches_per_shipment = 100;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing max_breaches_per_shipment must change checksum"
        );

        let mut config = config_original.clone();
        config.idempotency_window_seconds = 600;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing idempotency_window_seconds must change checksum"
        );

        let mut config = config_original.clone();
        config.creation_quota_max = 50;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing creation_quota_max must change checksum"
        );

        let mut config = config_original.clone();
        config.creation_quota_window_seconds = 7200;
        let checksum = compute_config_checksum(&config, &env);
        assert_ne!(
            checksum, checksum_original,
            "Changing creation_quota_window_seconds must change checksum"
        );
    }

    #[test]
    fn test_checksum_different_for_different_configs() {
        // Two different configs must produce different checksums
        let env = Env::default();
        let config1 = ContractConfig {
            batch_operation_limit: 10,
            ..Default::default()
        };
        let config2 = ContractConfig {
            batch_operation_limit: 20,
            ..Default::default()
        };

        let checksum1 = compute_config_checksum(&config1, &env);
        let checksum2 = compute_config_checksum(&config2, &env);

        assert_ne!(
            checksum1, checksum2,
            "Different configs must produce different checksums"
        );
    }

    #[test]
    fn test_checksum_stable_across_multiple_runs() {
        // Verify checksum stability across multiple independent computations
        let env = Env::default();
        let config = ContractConfig {
            shipment_ttl_threshold: 25_000,
            shipment_ttl_extension: 600_000,
            min_status_update_interval: 90,
            batch_operation_limit: 15,
            max_metadata_entries: 8,
            default_shipment_limit: 150,
            multisig_min_admins: 3,
            multisig_max_admins: 8,
            proposal_expiry_seconds: 864_000,
            deadline_grace_seconds: 43_200,
            deadline_warning_seconds: 86_400,
            idempotency_window_seconds: 300,
            auto_dispute_breach: false,
            max_milestones_per_shipment: 100,
            max_notes_per_shipment: 100,
            max_evidence_per_dispute: 100,
            max_breaches_per_shipment: 100,
            creation_quota_max: 0,
            creation_quota_window_seconds: 3600,
            auto_mint_nft: false,
            settlement_nft_contract_id: None,
        };

        let checksums = [
            compute_config_checksum(&config, &env),
            compute_config_checksum(&config, &env),
            compute_config_checksum(&config, &env),
            compute_config_checksum(&config, &env),
            compute_config_checksum(&config, &env),
        ];

        // All checksums should be identical
        for i in 1..checksums.len() {
            assert_eq!(
                checksums[0], checksums[i],
                "Checksum must be stable across multiple runs"
            );
        }
    }

    #[test]
    fn test_checksum_serialization_order_matters() {
        // Verify that field order in serialization is critical
        // Two configs with same values but different field order would have
        // different checksums if serialization order changed (which it shouldn't)
        let env = Env::default();

        let config1 = ContractConfig {
            shipment_ttl_threshold: 17_280,
            batch_operation_limit: 10,
            ..Default::default()
        };

        let config2 = ContractConfig {
            shipment_ttl_threshold: 17_280,
            batch_operation_limit: 10,
            ..Default::default()
        };

        // These should be identical since all fields are the same
        let checksum1 = compute_config_checksum(&config1, &env);
        let checksum2 = compute_config_checksum(&config2, &env);
        assert_eq!(checksum1, checksum2);
    }

    #[test]
    fn test_checksum_is_32_bytes() {
        // Verify checksum is always 32 bytes (SHA-256)
        let env = Env::default();
        let config = ContractConfig::default();
        let checksum = compute_config_checksum(&config, &env);
        assert_eq!(checksum.len(), 32, "Checksum must be 32 bytes (SHA-256)");
    }

    #[test]
    fn test_checksum_not_all_zeros() {
        // Verify checksum is not all zeros (sanity check)
        let env = Env::default();
        let config = ContractConfig::default();
        let checksum = compute_config_checksum(&config, &env);
        let bytes: [u8; 32] = checksum.to_array();
        assert!(
            bytes.iter().any(|&b| b != 0),
            "Checksum should not be all zeros"
        );
    }

    #[test]
    fn test_checksum_boundary_values() {
        // Test checksums with boundary values to ensure serialization handles them
        let env = Env::default();
        let config_min = ContractConfig {
            shipment_ttl_threshold: 1,
            shipment_ttl_extension: 1,
            min_status_update_interval: 10,
            batch_operation_limit: 1,
            max_metadata_entries: 1,
            default_shipment_limit: 1,
            multisig_min_admins: 2,
            multisig_max_admins: 2,
            proposal_expiry_seconds: 3_600,
            deadline_grace_seconds: 0,
            deadline_warning_seconds: 60,
            idempotency_window_seconds: 0,
            auto_dispute_breach: false,
            max_milestones_per_shipment: 1,
            max_notes_per_shipment: 1,
            max_evidence_per_dispute: 1,
            max_breaches_per_shipment: 1,
            creation_quota_max: 0,
            creation_quota_window_seconds: 3600,
            auto_mint_nft: false,
            settlement_nft_contract_id: None,
        };

        let config_max = ContractConfig {
            shipment_ttl_threshold: 1_000_000,
            shipment_ttl_extension: 10_000_000,
            min_status_update_interval: 86_400,
            batch_operation_limit: 100,
            max_metadata_entries: 50,
            default_shipment_limit: 10_000,
            multisig_min_admins: 2,
            multisig_max_admins: 50,
            proposal_expiry_seconds: 2_592_000,
            deadline_grace_seconds: 604_800,
            deadline_warning_seconds: 604_800,
            idempotency_window_seconds: 86_400,
            auto_dispute_breach: true,
            max_milestones_per_shipment: 1000,
            max_notes_per_shipment: 1000,
            max_evidence_per_dispute: 1000,
            max_breaches_per_shipment: 1000,
            creation_quota_max: 100,
            creation_quota_window_seconds: 86_400,
            auto_mint_nft: false,
            settlement_nft_contract_id: None,
        };

        let checksum_min = compute_config_checksum(&config_min, &env);
        let checksum_max = compute_config_checksum(&config_max, &env);

        // Both should be valid 32-byte checksums
        assert_eq!(checksum_min.len(), 32);
        assert_eq!(checksum_max.len(), 32);

        // They should be different
        assert_ne!(checksum_min, checksum_max);
    }

    #[test]
    fn test_checksum_single_bit_flip_changes_hash() {
        // Verify that even a single bit change produces a different checksum
        let env = Env::default();
        let config1 = ContractConfig {
            batch_operation_limit: 10,
            ..Default::default()
        };

        let config2 = ContractConfig {
            batch_operation_limit: 11, // Single unit change
            ..Default::default()
        };

        let checksum1 = compute_config_checksum(&config1, &env);
        let checksum2 = compute_config_checksum(&config2, &env);

        assert_ne!(
            checksum1, checksum2,
            "Even a single unit change must produce different checksum"
        );
    }
}
