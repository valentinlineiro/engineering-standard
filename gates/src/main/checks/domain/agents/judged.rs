//! The rules judged on the agent environments.

use super::{Environments, Named, unfixed};
use crate::checks::domain::coverage::assess::Ran;
use crate::checks::domain::shared::ReadError;

const LISTED: &[&str] = &["AGT-8"];
const FIXED: &[&str] = &["AGT-4"];

/// The rules judged on the environments of the change.
pub fn listed(found: Result<Environments, ReadError>) -> Ran {
    Ran {
        rules: LISTED,
        outcome: found.map(|found| found.unlisted()),
    }
}

/// The rules judged on what the environments are built from.
pub fn fixed(named: Result<Vec<Named>, ReadError>) -> Ran {
    Ran {
        rules: FIXED,
        outcome: named.map(|named| unfixed(&named)),
    }
}
