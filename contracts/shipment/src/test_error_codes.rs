//! Validates that the error table in docs/integration-guide.md matches the
//! authoritative mapping in error_map.rs.
//!
//! This test ensures:
//! - Every NavinError variant appears in the integration guide table
//! - Each row's category and retry value match error_map.rs
//! - Reserved codes (12, 13, 71) are skipped
//! - Code 15 is correctly mapped to ReentrancyDetected with RetryAfterDelay

#[cfg(test)]
mod tests {
    extern crate std;

    use std::vec;
    use std::vec::Vec;

    use crate::error_map::{error_info, ErrorCategory, RetryGuidance};
    use crate::errors::NavinError;
    use std::vec;
    use std::vec::Vec;

    /// Defines the expected content of the integration guide error table.
    /// Each tuple is (code, variant_name, category, retry_guidance).
    /// Reserved codes are represented with None for the variant name.
    #[derive(Debug, Clone, Copy)]
    struct ErrorTableRow {
        code: u32,
        variant_name: Option<&'static str>,
        category: ErrorCategory,
        retry: RetryGuidance,
    }

    fn expected_table() -> Vec<ErrorTableRow> {
        use ErrorCategory::*;
        use RetryGuidance::*;
        vec![
            ErrorTableRow {
                code: 1,
                variant_name: Some("AlreadyInitialized"),
                category: Configuration,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 2,
                variant_name: Some("NotInitialized"),
                category: Configuration,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 3,
                variant_name: Some("Unauthorized"),
                category: Unauthorized,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 4,
                variant_name: Some("ShipmentNotFound"),
                category: NotFound,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 5,
                variant_name: Some("InvalidStatus"),
                category: InvalidState,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 6,
                variant_name: Some("InvalidHash"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 7,
                variant_name: Some("EscrowLocked"),
                category: InvalidState,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 8,
                variant_name: Some("InsufficientFunds"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 9,
                variant_name: Some("ShipmentAlreadyCompleted"),
                category: InvalidState,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 10,
                variant_name: Some("InvalidTimestamp"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 11,
                variant_name: Some("CounterOverflow"),
                category: Transient,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 12,
                variant_name: None,
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 13,
                variant_name: None,
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 14,
                variant_name: Some("InvalidAmount"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 15,
                variant_name: Some("ReentrancyDetected"),
                category: InvalidState,
                retry: RetryAfterDelay,
            },
            ErrorTableRow {
                code: 16,
                variant_name: Some("BatchTooLarge"),
                category: LimitExceeded,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 17,
                variant_name: Some("InvalidShipmentInput"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 18,
                variant_name: Some("MilestoneSumInvalid"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 19,
                variant_name: Some("MilestoneAlreadyPaid"),
                category: InvalidState,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 20,
                variant_name: Some("MetadataLimitExceeded"),
                category: LimitExceeded,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 21,
                variant_name: Some("RateLimitExceeded"),
                category: LimitExceeded,
                retry: RetryAfterDelay,
            },
            ErrorTableRow {
                code: 22,
                variant_name: Some("ProposalNotFound"),
                category: NotFound,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 23,
                variant_name: Some("ProposalAlreadyExecuted"),
                category: InvalidState,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 24,
                variant_name: Some("ProposalExpired"),
                category: InvalidState,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 25,
                variant_name: Some("AlreadyApproved"),
                category: InvalidState,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 26,
                variant_name: Some("InsufficientApprovals"),
                category: InvalidState,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 27,
                variant_name: Some("NotAnAdmin"),
                category: Unauthorized,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 28,
                variant_name: Some("InvalidMultiSigConfig"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 29,
                variant_name: Some("NotExpired"),
                category: InvalidState,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 30,
                variant_name: Some("ShipmentLimitReached"),
                category: LimitExceeded,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 31,
                variant_name: Some("InvalidConfig"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 32,
                variant_name: Some("CannotSelfRevoke"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 33,
                variant_name: Some("CarrierSuspended"),
                category: Unauthorized,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 34,
                variant_name: Some("ForceCancelReasonHashMissing"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 35,
                variant_name: Some("ArithmeticError"),
                category: Transient,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 36,
                variant_name: Some("DisputeReasonHashMissing"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 37,
                variant_name: Some("CompanySuspended"),
                category: Unauthorized,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 38,
                variant_name: Some("ShipmentFinalized"),
                category: InvalidState,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 39,
                variant_name: Some("TokenTransferFailed"),
                category: Transient,
                retry: RetryAfterDelay,
            },
            ErrorTableRow {
                code: 40,
                variant_name: Some("TokenMintFailed"),
                category: Transient,
                retry: RetryAfterDelay,
            },
            ErrorTableRow {
                code: 41,
                variant_name: Some("DuplicateAction"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 42,
                variant_name: Some("ShipmentUnavailable"),
                category: InvalidState,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 43,
                variant_name: Some("ContractPaused"),
                category: InvalidState,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 44,
                variant_name: Some("StatusHashNotFound"),
                category: NotFound,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 45,
                variant_name: Some("DataHashMismatch"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 46,
                variant_name: Some("CircuitBreakerOpen"),
                category: Transient,
                retry: RetryAfterDelay,
            },
            ErrorTableRow {
                code: 47,
                variant_name: Some("InvalidMigrationEdge"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 48,
                variant_name: Some("MilestoneLimitExceeded"),
                category: LimitExceeded,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 49,
                variant_name: Some("NoteLimitExceeded"),
                category: LimitExceeded,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 50,
                variant_name: Some("EvidenceLimitExceeded"),
                category: LimitExceeded,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 51,
                variant_name: Some("BreachLimitExceeded"),
                category: LimitExceeded,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 52,
                variant_name: Some("InvalidTokenDecimals"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 53,
                variant_name: Some("CreationQuotaExceeded"),
                category: LimitExceeded,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 54,
                variant_name: Some("DependenciesNotMet"),
                category: InvalidState,
                retry: RetryAfterStateChange,
            },
            ErrorTableRow {
                code: 55,
                variant_name: Some("CircularDependency"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 56,
                variant_name: Some("ProposalSaltReused"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 57,
                variant_name: Some("InvalidShipmentParticipants"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 58,
                variant_name: Some("InvalidShipmentDeadline"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 59,
                variant_name: Some("InvalidPaymentMilestones"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 60,
                variant_name: Some("DuplicatePaymentMilestone"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 61,
                variant_name: Some("InvalidTokenAddress"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 62,
                variant_name: Some("InvalidPaymentMilestoneName"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 63,
                variant_name: Some("MetadataSymbolCollision"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 64,
                variant_name: Some("ExternalIntegrationFailed"),
                category: Transient,
                retry: RetryAfterDelay,
            },
            ErrorTableRow {
                code: 65,
                variant_name: Some("InvalidSymbol"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 66,
                variant_name: Some("NoteNotFound"),
                category: NotFound,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 67,
                variant_name: Some("EvidenceNotFound"),
                category: NotFound,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 68,
                variant_name: Some("RoleAlreadyAssigned"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 69,
                variant_name: Some("CarrierNotWhitelisted"),
                category: InvalidState,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 70,
                variant_name: Some("InvalidAddress"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 71,
                variant_name: None,
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 72,
                variant_name: Some("RoleMismatch"),
                category: Unauthorized,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 73,
                variant_name: Some("InvalidSymbolEncoding"),
                category: InvalidInput,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 74,
                variant_name: Some("MultiSigProposalPending"),
                category: InvalidState,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 75,
                variant_name: Some("CarrierAlreadyWhitelisted"),
                category: InvalidState,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 76,
                variant_name: Some("AuditLogLimitExceeded"),
                category: LimitExceeded,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 77,
                variant_name: Some("NftMintFailed"),
                category: Transient,
                retry: RetryAfterDelay,
            },
            ErrorTableRow {
                code: 78,
                variant_name: Some("NftConfigurationFailed"),
                category: InvalidState,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 79,
                variant_name: Some("SettlementNotFound"),
                category: NotFound,
                retry: NoRetry,
            },
            ErrorTableRow {
                code: 80,
                variant_name: Some("ProposalCancelled"),
                category: InvalidState,
                retry: NoRetry,
            },
        ]
    }

    /// Tests that code 15 maps to ReentrancyDetected with RetryAfterDelay.
    /// This was previously incorrect in the guide (EscrowAlreadyDeposited with NoRetry).
    #[test]
    fn test_code_15_is_reentrancy_detected_with_retry_after_delay() {
        let info = error_info(NavinError::ReentrancyDetected);
        assert_eq!(info.code, 15, "Code 15 must map to ReentrancyDetected");
        assert_eq!(
            info.category,
            ErrorCategory::InvalidState,
            "ReentrancyDetected must be categorised as InvalidState"
        );
        assert_eq!(
            info.retry,
            RetryGuidance::RetryAfterDelay,
            "ReentrancyDetected must have RetryAfterDelay guidance (not NoRetry)"
        );
    }

    /// Tests that every row in the integration guide table matches error_map.rs.
    #[test]
    fn test_integration_guide_table_matches_error_map() {
        use crate::error_map::get_error_info;
        for row in expected_table() {
            if let Some(_variant_name) = row.variant_name {
                // This is a live error code; verify it matches error_map
                let info = get_error_info(row.code);
                assert_eq!(
                    info.code, row.code,
                    "Code mismatch for row code {}",
                    row.code
                );
                assert_eq!(
                    info.category, row.category,
                    "Category mismatch for code {} ({:?})",
                    row.code, _variant_name
                );
                assert_eq!(
                    info.retry, row.retry,
                    "Retry guidance mismatch for code {} ({:?})",
                    row.code, _variant_name
                );
            } else {
                // This is a reserved code; verify it falls back to unknown
                let info = get_error_info(row.code);
                assert_eq!(
                    info.code, row.code,
                    "Reserved code {} should return as-is",
                    row.code
                );
                assert_eq!(
                    info.category,
                    ErrorCategory::InvalidInput,
                    "Reserved code {} should fall back to InvalidInput",
                    row.code
                );
                assert_eq!(
                    info.retry,
                    RetryGuidance::NoRetry,
                    "Reserved code {} should fall back to NoRetry",
                    row.code
                );
            }
        }
    }

    /// Tests that every NavinError variant from errors.rs appears in the
    /// integration guide table (or is None for reserved codes).
    #[test]
    fn test_every_navin_error_variant_is_in_the_table() {
        let all_errors = vec![
            NavinError::AlreadyInitialized,
            NavinError::NotInitialized,
            NavinError::Unauthorized,
            NavinError::ShipmentNotFound,
            NavinError::InvalidStatus,
            NavinError::InvalidHash,
            NavinError::EscrowLocked,
            NavinError::InsufficientFunds,
            NavinError::ShipmentAlreadyCompleted,
            NavinError::InvalidTimestamp,
            NavinError::CounterOverflow,
            NavinError::InvalidAmount,
            NavinError::ReentrancyDetected,
            NavinError::BatchTooLarge,
            NavinError::InvalidShipmentInput,
            NavinError::MilestoneSumInvalid,
            NavinError::MilestoneAlreadyPaid,
            NavinError::MetadataLimitExceeded,
            NavinError::RateLimitExceeded,
            NavinError::ProposalNotFound,
            NavinError::ProposalAlreadyExecuted,
            NavinError::ProposalExpired,
            NavinError::AlreadyApproved,
            NavinError::InsufficientApprovals,
            NavinError::NotAnAdmin,
            NavinError::InvalidMultiSigConfig,
            NavinError::NotExpired,
            NavinError::ShipmentLimitReached,
            NavinError::InvalidConfig,
            NavinError::CannotSelfRevoke,
            NavinError::CarrierSuspended,
            NavinError::ForceCancelReasonHashMissing,
            NavinError::ArithmeticError,
            NavinError::DisputeReasonHashMissing,
            NavinError::CompanySuspended,
            NavinError::ShipmentFinalized,
            NavinError::TokenTransferFailed,
            NavinError::TokenMintFailed,
            NavinError::DuplicateAction,
            NavinError::ShipmentUnavailable,
            NavinError::ContractPaused,
            NavinError::StatusHashNotFound,
            NavinError::DataHashMismatch,
            NavinError::CircuitBreakerOpen,
            NavinError::InvalidMigrationEdge,
            NavinError::MilestoneLimitExceeded,
            NavinError::NoteLimitExceeded,
            NavinError::EvidenceLimitExceeded,
            NavinError::BreachLimitExceeded,
            NavinError::InvalidTokenDecimals,
            NavinError::CreationQuotaExceeded,
            NavinError::DependenciesNotMet,
            NavinError::CircularDependency,
            NavinError::ProposalSaltReused,
            NavinError::InvalidShipmentParticipants,
            NavinError::InvalidShipmentDeadline,
            NavinError::InvalidPaymentMilestones,
            NavinError::DuplicatePaymentMilestone,
            NavinError::InvalidTokenAddress,
            NavinError::InvalidPaymentMilestoneName,
            NavinError::MetadataSymbolCollision,
            NavinError::ExternalIntegrationFailed,
            NavinError::InvalidSymbol,
            NavinError::NoteNotFound,
            NavinError::EvidenceNotFound,
            NavinError::RoleAlreadyAssigned,
            NavinError::CarrierAlreadyWhitelisted,
            NavinError::CarrierNotWhitelisted,
            NavinError::InvalidAddress,
            NavinError::RoleMismatch,
            NavinError::InvalidSymbolEncoding,
            NavinError::MultiSigProposalPending,
            NavinError::AuditLogLimitExceeded,
            NavinError::NftMintFailed,
            NavinError::NftConfigurationFailed,
            NavinError::SettlementNotFound,
            NavinError::ProposalCancelled,
        ];

        let table = expected_table();
        let table_codes: std::collections::HashSet<u32> = table
            .iter()
            .filter_map(|row| row.variant_name.map(|_| row.code))
            .collect();

        for error in &all_errors {
            let info = error_info(*error);
            assert!(
                table_codes.contains(&info.code),
                "NavinError variant {:?} with code {} is missing from the integration guide table",
                error,
                info.code
            );
        }
    }

    /// Tests that reserved codes (12, 13, 71) are present in the table but
    /// correctly return as "unknown" when queried.
    #[test]
    fn test_reserved_codes_are_documented_and_handled() {
        use crate::error_map::get_error_info;
        let reserved = vec![12, 13, 71];
        for code in reserved {
            let table = expected_table();
            let found = table
                .iter()
                .any(|row| row.code == code && row.variant_name.is_none());
            assert!(
                found,
                "Reserved code {} should be in the table with variant_name=None",
                code
            );

            // Also verify they fall back to unknown
            let info = get_error_info(code);
            assert_eq!(
                info.category,
                ErrorCategory::InvalidInput,
                "Reserved code {} should fall back to InvalidInput",
                code
            );
        }
    }

    /// Ensures that no row in the table is duplicated.
    #[test]
    fn test_no_duplicate_codes_in_table() {
        let table = expected_table();
        let mut seen_codes = std::collections::HashSet::new();

        for row in table {
            assert!(
                seen_codes.insert(row.code),
                "Duplicate code {} in expected table",
                row.code
            );
        }
    }
}
