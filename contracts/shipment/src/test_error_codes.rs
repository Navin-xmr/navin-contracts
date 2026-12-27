//! Keeps the error table in `docs/integration-guide.md` in step with the
//! contract: every `NavinError` code must have a row naming the right variant,
//! category and retry guidance, every row must name a real code, and the
//! reserved codes must stay unused.

extern crate std;

use crate::error_map::error_info;
use crate::errors::NavinError;
use std::{collections::BTreeMap, format, string::String, vec::Vec};

const GUIDE: &str = include_str!("../../../docs/integration-guide.md");
const RESERVED_CODES: [u32; 3] = [12, 13, 71];
/// Codes are probed up to this bound; raise it if the enum ever grows past it.
const MAX_PROBED_CODE: u32 = 512;

struct Row {
    variant: Option<String>,
    category: String,
    retry: String,
}

/// Parse `| code | `Variant` | Category | Retry |` rows out of the guide.
fn guide_rows() -> BTreeMap<u32, Row> {
    let mut rows = BTreeMap::new();
    for line in GUIDE.lines() {
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if cells.len() != 4 {
            continue;
        }
        let Ok(code) = cells[0].parse::<u32>() else {
            continue;
        };
        let variant = cells[1]
            .strip_prefix('`')
            .and_then(|v| v.strip_suffix('`'))
            .map(String::from);
        let row = Row {
            variant,
            category: String::from(cells[2]),
            retry: String::from(cells[3]),
        };
        assert!(
            rows.insert(code, row).is_none(),
            "code {code} appears twice in the guide table"
        );
    }
    assert!(
        !rows.is_empty(),
        "no error table rows found in docs/integration-guide.md"
    );
    rows
}

fn contract_errors() -> Vec<(u32, NavinError)> {
    (1..=MAX_PROBED_CODE)
        .filter_map(|code| {
            NavinError::try_from(soroban_sdk::Error::from_contract_error(code))
                .ok()
                .map(|e| (code, e))
        })
        .collect()
}

#[test]
fn every_error_code_has_a_matching_guide_row() {
    let rows = guide_rows();
    for (code, error) in contract_errors() {
        let row = rows
            .get(&code)
            .unwrap_or_else(|| panic!("code {code} ({error:?}) is missing from the guide table"));
        let info = error_info(error);
        assert_eq!(
            info.code, code,
            "error_map gives {error:?} code {}",
            info.code
        );
        assert_eq!(
            row.variant.as_deref(),
            Some(format!("{error:?}").as_str()),
            "code {code}"
        );
        assert_eq!(
            row.category,
            format!("{:?}", info.category),
            "category of code {code}"
        );
        assert_eq!(
            row.retry,
            format!("{:?}", info.retry),
            "retry guidance of code {code}"
        );
    }
}

#[test]
fn every_guide_row_names_a_real_or_reserved_code() {
    let live: BTreeMap<u32, NavinError> = contract_errors().into_iter().collect();
    for (code, row) in guide_rows() {
        if RESERVED_CODES.contains(&code) {
            assert!(
                row.variant.is_none(),
                "reserved code {code} must be marked (reserved)"
            );
            assert!(!live.contains_key(&code), "reserved code {code} is in use");
        } else {
            assert!(
                live.contains_key(&code),
                "guide lists code {code}, which the contract lacks"
            );
        }
    }
}

#[test]
fn reserved_codes_fall_back_to_unknown() {
    for code in RESERVED_CODES {
        let info = crate::error_map::get_error_info(code);
        assert_eq!(
            info.message,
            soroban_sdk::symbol_short!("unknown"),
            "code {code}"
        );
    }
}
