//! # Event Topic Constants
//!
//! Centralised `&str` constants for every event topic emitted by the Navin
//! Shipment contract.  Using named constants instead of inline string literals
//! prevents typo-drift, makes refactoring safe (a rename is a single-line
//! change here), and provides a single source of truth for off-chain consumers
//! that need to match topic names.
//!
//! ## Usage
//!
//! ```rust
//! use crate::event_topics;
//!
//! env.events().publish(
//!     (Symbol::new(env, event_topics::SHIPMENT_CREATED),),
//!     payload,
//! );
//! ```
//!
//! ## Backward Compatibility
//!
//! The string value of every constant **must** remain identical to what was
//! previously hard-coded at the call site.  Any change to a value is a
//! breaking change for off-chain indexers.

// ── Shipment lifecycle ────────────────────────────────────────────────────────

/// Emitted when a new shipment is registered on-chain.
pub const SHIPMENT_CREATED: &str = "shipment_created";

/// Emitted when a shipment transitions between lifecycle states.
pub const STATUS_UPDATED: &str = "status_updated";

/// Emitted when a carrier records a checkpoint milestone.
pub const MILESTONE_RECORDED: &str = "milestone_recorded";

/// Emitted when a shipment is cancelled (non-admin path).
pub const SHIPMENT_CANCELLED: &str = "shipment_cancelled";

/// Emitted when a shipment misses its deadline and is auto-cancelled.
pub const SHIPMENT_EXPIRED: &str = "shipment_expired";

/// Emitted when a shipment is successfully delivered.
pub const DELIVERY_SUCCESS: &str = "delivery_success";

// ── Escrow ────────────────────────────────────────────────────────────────────

/// Emitted when funds are locked into escrow for a shipment.
pub const ESCROW_DEPOSITED: &str = "escrow_deposited";

/// Emitted when escrowed funds are paid out to the carrier.
pub const ESCROW_RELEASED: &str = "escrow_released";

/// Emitted when escrowed funds are returned to the company.
pub const ESCROW_REFUNDED: &str = "escrow_refunded";

/// Emitted when a partial milestone-based escrow release is triggered.
pub const MILESTONE_PAYMENT_RELEASED: &str = "milestone_payment_released";

/// Emitted when a platform fee is collected from a deposit.
pub const PLATFORM_FEE_COLLECTED: &str = "platform_fee_collected";

// ── Disputes ──────────────────────────────────────────────────────────────────

/// Emitted when any party raises a dispute on a shipment.
pub const DISPUTE_RAISED: &str = "dispute_raised";

/// Emitted when an admin resolves a dispute.
pub const DISPUTE_RESOLVED: &str = "dispute_resolved";

// ── Condition breaches ────────────────────────────────────────────────────────

/// Emitted when a carrier reports an out-of-range sensor reading.
pub const CONDITION_BREACH: &str = "condition_breach";

// ── Carrier reputation ────────────────────────────────────────────────────────

/// Emitted to record a breach against the carrier's reputation index.
pub const CARRIER_BREACH: &str = "carrier_breach";

/// Emitted when a dispute is resolved against the carrier.
pub const CARRIER_DISPUTE_LOSS: &str = "carrier_dispute_loss";

/// Emitted when a carrier completes delivery after the deadline.
pub const CARRIER_LATE_DELIVERY: &str = "carrier_late_delivery";

/// Emitted when a carrier completes delivery on or before the deadline.
pub const CARRIER_ON_TIME_DELIVERY: &str = "carrier_on_time_delivery";

/// Emitted when a carrier-to-carrier handoff is completed.
pub const CARRIER_HANDOFF_COMPLETED: &str = "carrier_handoff_completed";

/// Emitted to track the ratio of checkpoints hit vs expected for a carrier.
pub const CARRIER_MILESTONE_RATE: &str = "carrier_milestone_rate";

// ── Admin & governance ────────────────────────────────────────────────────────

/// Emitted when a new administrator is proposed.
pub const ADMIN_PROPOSED: &str = "admin_proposed";

/// Emitted when the administrator role transfer is accepted.
pub const ADMIN_TRANSFERRED: &str = "admin_transferred";

/// Emitted when a pending administrator role transfer is cancelled by the
/// current admin before it is accepted.
pub const ADMIN_TRANSFER_CANCELLED: &str = "admin_transfer_cancelled";

/// Emitted when the contract WASM is upgraded.
pub const CONTRACT_UPGRADED: &str = "contract_upgraded";

/// Emitted when a migration report is generated after an upgrade.
pub const MIGRATION_REPORTED: &str = "migration_reported";

/// Emitted when the contract is paused.
pub const CONTRACT_PAUSED: &str = "contract_paused";

/// Emitted when the contract is unpaused.
pub const CONTRACT_UNPAUSED: &str = "contract_unpaused";

/// Emitted when an admin forcibly cancels a shipment (privileged path).
pub const FORCE_CANCELLED: &str = "force_cancelled";

/// Emitted when an admin forcibly releases escrow for a shipment to carrier (privileged path).
pub const FORCE_RELEASED: &str = "force_released";

/// Emitted when an admin forcibly refunds escrow for a shipment to company (privileged path).
pub const FORCE_REFUNDED: &str = "force_refunded";

/// Emitted when the platform fee configuration is updated.
pub const FEE_CONFIG_UPDATED: &str = "fee_config_updated";

/// Emitted once by `initialize`. `"init"` is the only topic string for this
/// event; indexers filter on it, so it must not be renamed.
pub const CONTRACT_INITIALIZED: &str = "init";

/// Emitted by `set_shipment_limit`. `"set_limit"` is the only topic string for
/// this event; indexers filter on it, so it must not be renamed.
pub const SHIPMENT_LIMIT_UPDATED: &str = "set_limit";

/// Emitted by `set_company_shipment_limit`. `"set_cmp_limit"` is the only topic
/// string for this event; indexers filter on it, so it must not be renamed.
pub const COMPANY_LIMIT_UPDATED: &str = "set_cmp_limit";

/// Emitted by `remove_company_shipment_limit` when a per-company override is
/// dropped and the company falls back to the global limit.
pub const COMPANY_LIMIT_REMOVED: &str = "company_limit_removed";

// ── RBAC ──────────────────────────────────────────────────────────────────────

/// Emitted when a role is revoked from an address.
pub const ROLE_REVOKED: &str = "role_revoked";

/// Emitted on every RBAC change (assign / revoke / suspend / reactivate).
pub const ROLE_CHANGED: &str = "role_changed";

/// Emitted when a carrier is added to a company's whitelist.
pub const WHITELIST_ADDED: &str = "add_wl";

/// Emitted when a carrier is removed from a company's whitelist.
pub const WHITELIST_REMOVED: &str = "rm_wl";

/// Emitted when multisig configuration is initialized or replaced.
pub const MULTISIG_INITIALIZED: &str = "ms_init";

/// Emitted when an admin approves a multisig proposal.
pub const PROPOSAL_APPROVED: &str = "approve";

/// Emitted when a multisig proposal is executed.
pub const PROPOSAL_EXECUTED: &str = "executed";

/// Emitted when a multisig proposal is cancelled.
pub const PROPOSAL_CANCELLED: &str = "proposal_cancelled";

// ── Audit trail ───────────────────────────────────────────────────────────────

/// Emitted when an audit-log entry records a role assignment.
pub const AUDIT_ROLE_ASSIGNED: &str = "audit_role_assigned";

/// Emitted when an audit-log entry records a role revocation.
pub const AUDIT_ROLE_REVOKED: &str = "audit_role_revoked";

/// Emitted when an audit-log entry records a role suspension.
pub const AUDIT_ROLE_SUSPENDED: &str = "audit_role_suspended";

/// Emitted when an audit-log entry records a role reactivation.
pub const AUDIT_ROLE_REACTIVATED: &str = "audit_role_reactivated";

/// Emitted when an audit-log entry records an admin transfer.
pub const AUDIT_ADMIN_TRANSFERRED: &str = "audit_admin_transferred";

/// Emitted when an audit-log entry records a carrier whitelist addition.
pub const AUDIT_CARRIER_WHITELISTED: &str = "audit_carrier_whitelisted";

/// Emitted when an audit-log entry records a carrier whitelist removal.
pub const AUDIT_CARRIER_UNWHITELISTED: &str = "audit_carrier_unwhitelisted";

/// Emitted when an audit-log entry records a company suspension.
pub const AUDIT_COMPANY_SUSPENDED: &str = "audit_company_suspended";

/// Emitted when an audit-log entry records a company reactivation.
pub const AUDIT_COMPANY_REACTIVATED: &str = "audit_company_reactivated";

/// Emitted when an audit-log entry records a carrier suspension.
pub const AUDIT_CARRIER_SUSPENDED: &str = "audit_carrier_suspended";

/// Emitted when an audit-log entry records a carrier reactivation.
pub const AUDIT_CARRIER_REACTIVATED: &str = "audit_carrier_reactivated";

/// Emitted when audit entries are cleaned up by admin (cleanup_audit_logs).
pub const AUDIT_CLEANUP: &str = "audit_cleanup";

// ── Carrier handoff ───────────────────────────────────────────────────────────

/// Emitted when a shipment is handed off to a new carrier.
pub const CARRIER_HANDOFF: &str = "carrier_handoff";

// ── Shipment dependencies ─────────────────────────────────────────────────────

/// Emitted when a company chains a shipment behind a prerequisite via
/// `add_shipment_dependency`.
pub const SHIPMENT_DEPENDENCY_ADDED: &str = "shipment_dependency_added";

/// Emitted when a company removes a dependency edge via
/// `remove_shipment_dependency`, ungating the dependent shipment.
pub const SHIPMENT_DEPENDENCY_REMOVED: &str = "dep_removed";

// ── Notifications ─────────────────────────────────────────────────────────────

/// Emitted to trigger push notifications, emails, or in-app alerts.
pub const NOTIFICATION: &str = "notification";

// ── Evidence ─────────────────────────────────────────────────────────────────

/// Emitted when dispute evidence is appended (append-only).
pub const EVIDENCE_ADDED: &str = "evidence_added";

// ── Archival ─────────────────────────────────────────────────────────────────

/// Emitted when a terminal shipment is moved to temporary (archive) storage
/// by `archive_shipment`.
pub const SHIPMENT_ARCHIVED: &str = "shipment_archived";

// ── Circuit breaker ──────────────────────────────────────────────────────────

/// Emitted when the token-transfer circuit breaker trips to the open state.
pub const CIRCUIT_BREAKER_OPENED: &str = "circuit_breaker_opened";

/// Emitted when an admin manually resets the circuit breaker to closed.
pub const CIRCUIT_BREAKER_RESET: &str = "circuit_breaker_reset";

// ── Hash domain-separation prefixes by event family ──────────────────────────
//
// These `u8` tags are prepended to every idempotency-key hash input to
// bind each key to its event-family context.  Using a per-family tag means
// that the same external payload hash submitted to two different event
// families always produces distinct idempotency keys, preventing
// cross-context hash collisions.
//
// ## Callers computing off-chain hashes
//
// Off-chain clients SHOULD prefix their raw payload with the appropriate
// constant before hashing (e.g. `SHA-256(domain_tag_byte || raw_payload)`)
// so that hashes are naturally scoped to their family.
//
// ## Assignment rules
// - Each event family gets a unique, stable `u8` discriminant.
// - Values MUST NOT be reused or renumbered; doing so is a breaking change.

/// Domain tag for shipment-lifecycle events
/// (`shipment_created`, `status_updated`, `milestone_recorded`,
///  `shipment_cancelled`, `shipment_expired`, `delivery_success`).
pub const HASH_DOMAIN_SHIPMENT: u8 = 0x01;

/// Domain tag for escrow-operation events
/// (`escrow_deposited`, `escrow_released`, `escrow_refunded`).
pub const HASH_DOMAIN_ESCROW: u8 = 0x02;

/// Domain tag for dispute-related events
/// (`dispute_raised`, `dispute_resolved`).
pub const HASH_DOMAIN_DISPUTE: u8 = 0x03;

/// Domain tag for condition-breach / sensor-data events
/// (`condition_breach`, `carrier_breach`).
pub const HASH_DOMAIN_CONDITION: u8 = 0x04;

/// Domain tag for carrier-reputation events
/// (`carrier_late_delivery`, `carrier_on_time_delivery`,
///  `carrier_handoff`, `carrier_handoff_completed`,
///  `carrier_milestone_rate`, `carrier_dispute_loss`).
pub const HASH_DOMAIN_CARRIER: u8 = 0x05;

/// Domain tag for admin / governance events
/// (`admin_proposed`, `admin_transferred`, `contract_upgraded`,
///  `migration_reported`, `contract_paused`, `contract_unpaused`,
///  `force_cancelled`, `force_released`, `force_refunded`).
pub const HASH_DOMAIN_ADMIN: u8 = 0x06;

/// Domain tag for RBAC events
/// (`role_revoked`, `role_changed`).
pub const HASH_DOMAIN_RBAC: u8 = 0x07;

/// Domain tag for notification events (`notification`).
pub const HASH_DOMAIN_NOTIFICATION: u8 = 0x08;

// 0x09 was `HASH_DOMAIN_NOTE` (for the removed `note_appended` topic). It is
// retired and must not be reused.

/// Domain tag for platform-level events (`platform_fee_collected`, `fee_config_updated`).
pub const HASH_DOMAIN_PLATFORM: u8 = 0x0B;

// ── Escrow freeze ─────────────────────────────────────────────────────────────

/// Emitted when escrow is frozen due to a dispute or safety control.
/// Contains a structured reason code (`EscrowFreezeReason`) so that
/// indexers can classify the freeze without parsing free-form text.
pub const ESCROW_FROZEN: &str = "escrow_frozen";

/// Emitted when the settlement-proof NFT could not be minted for a final
/// settlement. The settlement itself still completes.
pub const PROOF_MINT_FAILED: &str = "proof_mint_failed";

pub const CARRIER_SUSPENDED: &str = "carrier_suspended";
pub const CARRIER_REACTIVATED: &str = "carrier_reactivated";
pub const DELIVERY_CONFIRMED: &str = "delivery_confirmed";
pub const GEOFENCE_EVENT: &str = "geofence_event";
pub const ETA_UPDATED: &str = "eta_updated";
pub const PROPOSAL_DIGEST: &str = "proposal_digest";
/// Emitted when a multisig proposal is created, with enough detail (proposer,
/// action, expiry) for a signer who missed the off-chain notice to still
/// learn what is pending and act on it.
pub const PROPOSAL_CREATED: &str = "proposal_created";
pub const CONFIG_UPDATED: &str = "config_updated";
pub const QUOTA_SET: &str = "quota_set";

/// Emitted when shipment metadata is updated.
pub const METADATA_UPDATED: &str = "metadata_updated";

/// Every event topic this contract emits. Tests iterate it so a new topic is
/// checked against the Symbol length limit and `compute_idempotency_key`.
#[cfg(test)]
pub(crate) const ALL_TOPICS: &[&str] = &[
    SHIPMENT_CREATED,
    STATUS_UPDATED,
    MILESTONE_RECORDED,
    SHIPMENT_CANCELLED,
    SHIPMENT_EXPIRED,
    DELIVERY_SUCCESS,
    ESCROW_DEPOSITED,
    ESCROW_RELEASED,
    ESCROW_REFUNDED,
    MILESTONE_PAYMENT_RELEASED,
    PLATFORM_FEE_COLLECTED,
    DISPUTE_RAISED,
    DISPUTE_RESOLVED,
    CONDITION_BREACH,
    CARRIER_BREACH,
    CARRIER_DISPUTE_LOSS,
    CARRIER_LATE_DELIVERY,
    CARRIER_ON_TIME_DELIVERY,
    CARRIER_HANDOFF_COMPLETED,
    CARRIER_MILESTONE_RATE,
    ADMIN_PROPOSED,
    ADMIN_TRANSFERRED,
    ADMIN_TRANSFER_CANCELLED,
    CONTRACT_UPGRADED,
    MIGRATION_REPORTED,
    CONTRACT_PAUSED,
    CONTRACT_UNPAUSED,
    FORCE_CANCELLED,
    FORCE_RELEASED,
    FORCE_REFUNDED,
    FEE_CONFIG_UPDATED,
    CONTRACT_INITIALIZED,
    SHIPMENT_LIMIT_UPDATED,
    COMPANY_LIMIT_UPDATED,
    COMPANY_LIMIT_REMOVED,
    ROLE_REVOKED,
    ROLE_CHANGED,
    WHITELIST_ADDED,
    WHITELIST_REMOVED,
    MULTISIG_INITIALIZED,
    PROPOSAL_APPROVED,
    PROPOSAL_EXECUTED,
    PROPOSAL_CANCELLED,
    AUDIT_ROLE_ASSIGNED,
    AUDIT_ROLE_REVOKED,
    AUDIT_ROLE_SUSPENDED,
    AUDIT_ROLE_REACTIVATED,
    AUDIT_ADMIN_TRANSFERRED,
    AUDIT_CARRIER_WHITELISTED,
    AUDIT_CARRIER_UNWHITELISTED,
    AUDIT_COMPANY_SUSPENDED,
    AUDIT_COMPANY_REACTIVATED,
    AUDIT_CARRIER_SUSPENDED,
    AUDIT_CARRIER_REACTIVATED,
    AUDIT_CLEANUP,
    CARRIER_HANDOFF,
    SHIPMENT_DEPENDENCY_ADDED,
    SHIPMENT_DEPENDENCY_REMOVED,
    NOTIFICATION,
    EVIDENCE_ADDED,
    ESCROW_FROZEN,
    PROOF_MINT_FAILED,
    CARRIER_SUSPENDED,
    CARRIER_REACTIVATED,
    DELIVERY_CONFIRMED,
    GEOFENCE_EVENT,
    ETA_UPDATED,
    PROPOSAL_DIGEST,
    PROPOSAL_CREATED,
    CONFIG_UPDATED,
    QUOTA_SET,
    METADATA_UPDATED,
    SHIPMENT_ARCHIVED,
    CIRCUIT_BREAKER_OPENED,
    CIRCUIT_BREAKER_RESET,
];

/// Topics whose hash domain is *not* the shipment default, paired with the
/// domain they belong to.
///
/// Shipment-lifecycle topics are intentionally absent: they resolve through the
/// fallback, which keeps their previously emitted keys byte-identical.
const NON_DEFAULT_HASH_DOMAINS: &[(&str, u8)] = &[
    // Escrow operations
    (ESCROW_DEPOSITED, HASH_DOMAIN_ESCROW),
    (ESCROW_RELEASED, HASH_DOMAIN_ESCROW),
    (ESCROW_REFUNDED, HASH_DOMAIN_ESCROW),
    (MILESTONE_PAYMENT_RELEASED, HASH_DOMAIN_ESCROW),
    (ESCROW_FROZEN, HASH_DOMAIN_ESCROW),
    (PROOF_MINT_FAILED, HASH_DOMAIN_ESCROW),
    // Disputes
    (DISPUTE_RAISED, HASH_DOMAIN_DISPUTE),
    (DISPUTE_RESOLVED, HASH_DOMAIN_DISPUTE),
    (EVIDENCE_ADDED, HASH_DOMAIN_DISPUTE),
    // Condition / sensor breaches
    (CONDITION_BREACH, HASH_DOMAIN_CONDITION),
    (CARRIER_BREACH, HASH_DOMAIN_CONDITION),
    (GEOFENCE_EVENT, HASH_DOMAIN_CONDITION),
    // Carrier reputation and lifecycle
    (CARRIER_DISPUTE_LOSS, HASH_DOMAIN_CARRIER),
    (CARRIER_LATE_DELIVERY, HASH_DOMAIN_CARRIER),
    (CARRIER_ON_TIME_DELIVERY, HASH_DOMAIN_CARRIER),
    (CARRIER_HANDOFF, HASH_DOMAIN_CARRIER),
    (SHIPMENT_DEPENDENCY_ADDED, HASH_DOMAIN_SHIPMENT),
    (SHIPMENT_DEPENDENCY_REMOVED, HASH_DOMAIN_SHIPMENT),
    (CARRIER_HANDOFF_COMPLETED, HASH_DOMAIN_CARRIER),
    (CARRIER_MILESTONE_RATE, HASH_DOMAIN_CARRIER),
    (CARRIER_SUSPENDED, HASH_DOMAIN_CARRIER),
    (CARRIER_REACTIVATED, HASH_DOMAIN_CARRIER),
    // Admin / governance
    (ADMIN_PROPOSED, HASH_DOMAIN_ADMIN),
    (ADMIN_TRANSFERRED, HASH_DOMAIN_ADMIN),
    (ADMIN_TRANSFER_CANCELLED, HASH_DOMAIN_ADMIN),
    (CONTRACT_UPGRADED, HASH_DOMAIN_ADMIN),
    (MIGRATION_REPORTED, HASH_DOMAIN_ADMIN),
    (CONTRACT_PAUSED, HASH_DOMAIN_ADMIN),
    (CONTRACT_UNPAUSED, HASH_DOMAIN_ADMIN),
    (FORCE_CANCELLED, HASH_DOMAIN_ADMIN),
    (FORCE_RELEASED, HASH_DOMAIN_ADMIN),
    (FORCE_REFUNDED, HASH_DOMAIN_ADMIN),
    (CONTRACT_INITIALIZED, HASH_DOMAIN_ADMIN),
    (SHIPMENT_LIMIT_UPDATED, HASH_DOMAIN_ADMIN),
    (COMPANY_LIMIT_UPDATED, HASH_DOMAIN_ADMIN),
    (COMPANY_LIMIT_REMOVED, HASH_DOMAIN_ADMIN),
    (PROPOSAL_DIGEST, HASH_DOMAIN_ADMIN),
    (PROPOSAL_CREATED, HASH_DOMAIN_ADMIN),
    (CONFIG_UPDATED, HASH_DOMAIN_ADMIN),
    (QUOTA_SET, HASH_DOMAIN_ADMIN),
    (CIRCUIT_BREAKER_OPENED, HASH_DOMAIN_ADMIN),
    (CIRCUIT_BREAKER_RESET, HASH_DOMAIN_ADMIN),
    // Whitelist / multisig / proposals (RBAC and admin domains)
    (WHITELIST_ADDED, HASH_DOMAIN_RBAC),
    (WHITELIST_REMOVED, HASH_DOMAIN_RBAC),
    (MULTISIG_INITIALIZED, HASH_DOMAIN_ADMIN),
    (PROPOSAL_APPROVED, HASH_DOMAIN_ADMIN),
    (PROPOSAL_EXECUTED, HASH_DOMAIN_ADMIN),
    // Audit cleanup and audit trail events (admin domain)
    (AUDIT_CLEANUP, HASH_DOMAIN_ADMIN),
    (AUDIT_ROLE_ASSIGNED, HASH_DOMAIN_ADMIN),
    (AUDIT_ROLE_REVOKED, HASH_DOMAIN_ADMIN),
    (AUDIT_ROLE_SUSPENDED, HASH_DOMAIN_ADMIN),
    (AUDIT_ROLE_REACTIVATED, HASH_DOMAIN_ADMIN),
    (AUDIT_ADMIN_TRANSFERRED, HASH_DOMAIN_ADMIN),
    (AUDIT_CARRIER_WHITELISTED, HASH_DOMAIN_ADMIN),
    (AUDIT_CARRIER_UNWHITELISTED, HASH_DOMAIN_ADMIN),
    (AUDIT_COMPANY_SUSPENDED, HASH_DOMAIN_ADMIN),
    (AUDIT_COMPANY_REACTIVATED, HASH_DOMAIN_ADMIN),
    (AUDIT_CARRIER_SUSPENDED, HASH_DOMAIN_ADMIN),
    (AUDIT_CARRIER_REACTIVATED, HASH_DOMAIN_ADMIN),
    // RBAC
    (ROLE_REVOKED, HASH_DOMAIN_RBAC),
    (ROLE_CHANGED, HASH_DOMAIN_RBAC),
    // Notifications
    (NOTIFICATION, HASH_DOMAIN_NOTIFICATION),
    // Platform-level fee events
    (PLATFORM_FEE_COLLECTED, HASH_DOMAIN_PLATFORM),
    (FEE_CONFIG_UPDATED, HASH_DOMAIN_PLATFORM),
];

/// Resolves the hash domain tag for an event topic `Symbol`.
///
/// This is the on-chain entry point: `Symbol` cannot be read back as a `&str`
/// inside the guest, so each candidate topic is re-interned and compared.
/// Only non-default domains are in the table, so shipment-lifecycle events —
/// the hot path — fall through without a match.
pub fn hash_domain_for_symbol(env: &soroban_sdk::Env, event_type: &soroban_sdk::Symbol) -> u8 {
    for (topic, domain) in NON_DEFAULT_HASH_DOMAINS {
        if *event_type == soroban_sdk::Symbol::new(env, topic) {
            return *domain;
        }
    }
    HASH_DOMAIN_SHIPMENT
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use alloc::format;
    use alloc::string::ToString;

    #[test]
    fn every_event_topic_has_a_shipment_documentation_heading() {
        let source = include_str!("event_topics.rs");
        let shipment_docs = include_str!("../../../docs/events.md")
            .split("\n## Token Contract Reference")
            .next()
            .expect("shipment event documentation section");

        for line in source.lines() {
            let Some(constant) = line.trim().strip_prefix("pub const ") else {
                continue;
            };
            let Some((_, value)) = constant.split_once(": &str = \"") else {
                continue;
            };
            let Some(topic) = value.strip_suffix("\";") else {
                continue;
            };
            let heading = format!("### `{topic}`");

            assert!(
                shipment_docs.lines().any(|line| line.starts_with(&heading)),
                "Missing shipment event documentation heading for topic '{topic}'"
            );
        }
    }

    // ── Length guard ─────────────────────────────────────────────────────────
    // Soroban Symbol values are limited to 32 characters.  This test catches
    // any constant that would silently fail at runtime.

    #[test]
    fn all_topic_constants_are_within_symbol_length_limit() {
        for topic in ALL_TOPICS {
            assert!(
                topic.len() <= 32,
                "Topic '{}' exceeds Soroban Symbol 32-char limit (len={})",
                topic,
                topic.len()
            );
        }
    }

    // ── Value regression guard ────────────────────────────────────────────────
    // These assertions ensure that no constant value is accidentally changed,
    // which would break off-chain indexers that match topic strings.

    #[test]
    fn topic_values_are_backward_compatible() {
        // Pinned string values, in the same order as `ALL_TOPICS`. Adding a
        // topic to `ALL_TOPICS` without pinning its value here fails the
        // length check below.
        let expected: &[&str] = &[
            "shipment_created",
            "status_updated",
            "milestone_recorded",
            "shipment_cancelled",
            "shipment_expired",
            "delivery_success",
            "escrow_deposited",
            "escrow_released",
            "escrow_refunded",
            "milestone_payment_released",
            "platform_fee_collected",
            "dispute_raised",
            "dispute_resolved",
            "condition_breach",
            "carrier_breach",
            "carrier_dispute_loss",
            "carrier_late_delivery",
            "carrier_on_time_delivery",
            "carrier_handoff_completed",
            "carrier_milestone_rate",
            "admin_proposed",
            "admin_transferred",
            "admin_transfer_cancelled",
            "contract_upgraded",
            "migration_reported",
            "contract_paused",
            "contract_unpaused",
            "force_cancelled",
            "force_released",
            "force_refunded",
            "fee_config_updated",
            "init",
            "set_limit",
            "set_cmp_limit",
            "company_limit_removed",
            "role_revoked",
            "role_changed",
            "add_wl",
            "rm_wl",
            "ms_init",
            "approve",
            "executed",
            "proposal_cancelled",
            "audit_role_assigned",
            "audit_role_revoked",
            "audit_role_suspended",
            "audit_role_reactivated",
            "audit_admin_transferred",
            "audit_carrier_whitelisted",
            "audit_carrier_unwhitelisted",
            "audit_company_suspended",
            "audit_company_reactivated",
            "audit_carrier_suspended",
            "audit_carrier_reactivated",
            "audit_cleanup",
            "carrier_handoff",
            "shipment_dependency_added",
            "dep_removed",
            "notification",
            "evidence_added",
            "escrow_frozen",
            "proof_mint_failed",
            "carrier_suspended",
            "carrier_reactivated",
            "delivery_confirmed",
            "geofence_event",
            "eta_updated",
            "proposal_digest",
            "proposal_created",
            "config_updated",
            "quota_set",
            "metadata_updated",
            "shipment_archived",
            "circuit_breaker_opened",
            "circuit_breaker_reset",
        ];
        assert_eq!(
            ALL_TOPICS.len(),
            expected.len(),
            "ALL_TOPICS and the pinned values list must stay in sync"
        );
        for (topic, value) in ALL_TOPICS.iter().zip(expected) {
            assert_eq!(
                topic, value,
                "Topic value changed: '{}' != '{}'",
                topic, value
            );
        }
    }

    #[test]
    fn all_topic_constants_are_unique() {
        let mut topics = [""; ALL_TOPICS.len()];
        topics.copy_from_slice(ALL_TOPICS);
        topics.sort_unstable();
        // After sorting, any duplicates are adjacent — windows(2) catches them.
        for pair in topics.windows(2) {
            assert_ne!(
                pair[0], pair[1],
                "Duplicate topic constant value detected: '{}'",
                pair[0]
            );
        }
    }

    /// Every `pub const ...: &str` declared in this file must be listed in
    /// `ALL_TOPICS`, so the guard tests above cannot silently skip a topic.
    #[test]
    fn all_topics_covers_every_topic_constant() {
        let source = include_str!("event_topics.rs");
        let mut declared = 0;
        for line in source.lines() {
            let Some(rest) = line.strip_prefix("pub const ") else {
                continue;
            };
            let Some((_, value)) = rest.split_once(": &str = \"") else {
                continue;
            };
            let value = value.trim_end_matches("\";");
            declared += 1;
            assert!(
                ALL_TOPICS.contains(&value),
                "Topic '{}' is declared but missing from ALL_TOPICS",
                value
            );
        }
        assert_eq!(declared, ALL_TOPICS.len());
    }

    #[test]
    fn force_actions_use_admin_hash_domain() {
        let env = soroban_sdk::Env::default();
        for topic in [FORCE_CANCELLED, FORCE_RELEASED, FORCE_REFUNDED] {
            assert_eq!(
                hash_domain_for_symbol(&env, &soroban_sdk::Symbol::new(&env, topic)),
                HASH_DOMAIN_ADMIN,
                "'{}' must hash under the admin domain",
                topic
            );
        }
    }

    #[test]
    fn circuit_breaker_topics_use_admin_hash_domain() {
        let env = soroban_sdk::Env::default();
        for topic in [CIRCUIT_BREAKER_OPENED, CIRCUIT_BREAKER_RESET] {
            assert_eq!(
                hash_domain_for_symbol(&env, &soroban_sdk::Symbol::new(&env, topic)),
                HASH_DOMAIN_ADMIN,
                "'{}' must hash under the admin domain",
                topic
            );
        }
    }

    /// Returns the part of `source` before its inline `#[cfg(test)] mod … {`
    /// block, so test-only code is not scanned.
    fn strip_inline_test_module(source: &str) -> &str {
        let mut search_from = 0;
        while let Some(pos) = source[search_from..].find("#[cfg(test)]") {
            let start = search_from + pos;
            let after = source[start + "#[cfg(test)]".len()..].trim_start();
            let line = after.lines().next().unwrap_or("");
            if line.starts_with("mod ") && line.trim_end().ends_with('{') {
                return &source[..start];
            }
            search_from = start + "#[cfg(test)]".len();
        }
        source
    }

    /// Returns the topic tuple of every `.publish(` call in `source`, with
    /// whitespace removed.
    fn published_topic_tuples(source: &str) -> alloc::vec::Vec<alloc::string::String> {
        let compact: alloc::string::String =
            source.chars().filter(|c| !c.is_whitespace()).collect();
        let mut topics = alloc::vec::Vec::new();
        let mut rest = compact.as_str();
        while let Some(pos) = rest.find(".publish((") {
            let tuple = &rest[pos + ".publish(".len()..];
            let mut depth = 0usize;
            let mut end = tuple.len();
            for (i, c) in tuple.char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            end = i + 1;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            topics.push(alloc::string::String::from(&tuple[..end]));
            rest = &tuple[end..];
        }
        topics
    }

    /// Every event topic in non-test source must come from a constant in this
    /// file, never from a string literal passed to `Symbol::new` or
    /// `symbol_short!`, so the guard tests above see every topic.
    #[test]
    fn no_string_literal_event_topics_in_non_test_source() {
        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut scanned = 0;
        for entry in std::fs::read_dir(&src_dir).expect("read src dir") {
            let path = entry.expect("dir entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_string();
            if name.starts_with("test") || name.contains("_test") {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("read source file");
            scanned += 1;
            for topic in published_topic_tuples(strip_inline_test_module(&source)) {
                let literal_symbol = topic
                    .split("Symbol::new(")
                    .skip(1)
                    .any(|args| args.split(')').next().unwrap_or("").contains('"'));
                assert!(
                    !literal_symbol && !topic.contains("symbol_short!(\""),
                    "{name} publishes an event with a string-literal topic: {topic}. \
                     Add a constant to event_topics.rs instead."
                );
            }
        }
        assert!(scanned > 0, "no source files were scanned");
    }

    /// Verifies that every hash domain-separation prefix has a unique `u8` value.
    ///
    /// Adding a new family domain tag must not reuse an existing discriminant;
    /// this test is the compile-time-adjacent guard against that mistake.
    #[test]
    fn all_hash_domain_constants_are_unique() {
        let mut domains = [
            HASH_DOMAIN_SHIPMENT,
            HASH_DOMAIN_ESCROW,
            HASH_DOMAIN_DISPUTE,
            HASH_DOMAIN_CONDITION,
            HASH_DOMAIN_CARRIER,
            HASH_DOMAIN_ADMIN,
            HASH_DOMAIN_RBAC,
            HASH_DOMAIN_NOTIFICATION,
            HASH_DOMAIN_PLATFORM,
        ];
        domains.sort_unstable();
        for pair in domains.windows(2) {
            assert_ne!(
                pair[0], pair[1],
                "Duplicate HASH_DOMAIN constant value detected: 0x{:02X}",
                pair[0]
            );
        }
    }

    /// Verifies that each domain constant has the exact value specified in the
    /// design.  Changing a value is a breaking change for off-chain indexers.
    #[test]
    fn hash_domain_constant_values_are_stable() {
        assert_eq!(HASH_DOMAIN_SHIPMENT, 0x01);
        assert_eq!(HASH_DOMAIN_ESCROW, 0x02);
        assert_eq!(HASH_DOMAIN_DISPUTE, 0x03);
        assert_eq!(HASH_DOMAIN_CONDITION, 0x04);
        assert_eq!(HASH_DOMAIN_CARRIER, 0x05);
        assert_eq!(HASH_DOMAIN_ADMIN, 0x06);
        assert_eq!(HASH_DOMAIN_RBAC, 0x07);
        assert_eq!(HASH_DOMAIN_NOTIFICATION, 0x08);
        assert_eq!(HASH_DOMAIN_PLATFORM, 0x0B);
    }
}
