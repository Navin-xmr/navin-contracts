//! # Event Topic Constants
//!
//! Centralised topic constants for every event emitted by the Navin Shipment
//! NFT contract, mirroring `contracts/token/src/event_topics.rs`. Using named
//! constants instead of inline `symbol_short!` literals prevents typo-drift,
//! makes refactoring safe, and provides a single source of truth for
//! off-chain indexers that match topic names.
//!
//! ## Schema versioning
//!
//! Every event is published with a two-element topic tuple:
//!
//! ```text
//! env.events().publish(
//!     (event_topics::MINT, event_topics::EVENT_SCHEMA_VERSION),
//!     payload,
//! );
//! ```
//!
//! The first element is the event name (unchanged from the historical
//! `symbol_short!` literal, so existing indexers keep matching); the second
//! element is the schema version, giving indexers a stable way to detect
//! payload shape changes without breaking on the name alone.
//!
//! ## Backward Compatibility
//!
//! The string value of every event-name constant **must** remain identical to
//! what was previously hard-coded at the call site. Any change to a value is a
//! breaking change for off-chain indexers.

use soroban_sdk::{symbol_short, Symbol};

/// Schema version string carried by every NFT event as the second topic
/// element. Bump only when a payload shape changes in a way indexers must
/// branch on.
pub const EVENT_SCHEMA_VERSION_STR: &str = "v1";

/// Schema version symbol carried by every NFT event as the second topic
/// element. Must always match [`EVENT_SCHEMA_VERSION_STR`].
pub const EVENT_SCHEMA_VERSION: Symbol = symbol_short!("v1");

// ── Lifecycle ────────────────────────────────────────────────────────────────

/// Contract initialization.
pub const INIT: Symbol = symbol_short!("init");

// ── Supply ───────────────────────────────────────────────────────────────────

/// Token minted. Payload: `(token_id, to, timestamp)`.
pub const MINT: Symbol = symbol_short!("mint");

/// Token burned. Payload: `(token_id, caller, timestamp)`.
pub const BURN: Symbol = symbol_short!("burn");

/// Owner approved burning a token. Payload: `(owner, token_id, timestamp)`.
pub const BURN_APPROVED: Symbol = symbol_short!("burn_ok");

/// Owner revoked a burn approval. Payload: `(owner, token_id, timestamp)`.
pub const BURN_APPROVAL_REVOKED: Symbol = symbol_short!("burn_rv");

/// Batch of tokens minted. Payload: `(token_ids, recipients, timestamp)`.
pub const MINT_BATCH: Symbol = symbol_short!("mintbatch");

/// Batch of tokens burned. Payload: `(token_ids, caller, timestamp)`.
pub const BURN_BATCH: Symbol = symbol_short!("burnbatch");

// ── Transfers ────────────────────────────────────────────────────────────────

/// Token transferred. Payload: `(token_id, from, to, timestamp)`.
pub const TRANSFER: Symbol = symbol_short!("xfer");

/// Token operator approved. Payload: `(owner, operator, token_id, expiration_ledger, timestamp)`.
pub const APPROVAL: Symbol = symbol_short!("approve");

/// Token operator approval revoked. Payload: `(owner, operator, token_id, timestamp)`.
pub const APPROVAL_REVOKED: Symbol = symbol_short!("revoked");

// ── Admin ────────────────────────────────────────────────────────────────────

/// Admin transfer proposed. Payload: `(admin, proposed_admin, timestamp)`.
pub const ADMIN_PROPOSED: Symbol = symbol_short!("admp");

/// Admin role transferred. Payload: `(old_admin, new_admin, timestamp)`.
pub const ADMIN_TRANSFER: Symbol = symbol_short!("admin");

/// Pending admin transfer cancelled. Payload: `(admin, proposed_admin, timestamp)`.
pub const ADMIN_CANCELLED: Symbol = symbol_short!("admin_can");

/// Contract paused. Payload: `(admin, timestamp)`.
pub const PAUSED: Symbol = symbol_short!("paused");

/// Contract unpaused. Payload: `(admin, timestamp)`.
pub const UNPAUSED: Symbol = symbol_short!("unpaused");

// ── Metadata ─────────────────────────────────────────────────────────────────

/// Collection base URI changed. Payload: `(admin, base_uri, timestamp)`.
pub const BASE_URI: Symbol = symbol_short!("baseuri");

/// Per-token metadata URI changed. Payload: `(admin, token_id, uri, timestamp)`.
pub const TOKEN_URI: Symbol = symbol_short!("tokenuri");
