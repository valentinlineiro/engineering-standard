//! A run of the tests of a product without a fix, and what came of it.

use super::Outcome;

/// The tests of a product, to run with these folders as the base has them.
pub struct Fix<'held> {
    pub product: &'held str,
    pub restored: &'held [String],
    /// The levels of the tests the record cites, the only ones to run.
    pub levels: &'held [String],
}

/// What the tests did without the fix.
pub struct Rerun {
    pub ran: Vec<Outcome>,
    /// Why they did not build.
    pub unbuilt: Option<String>,
}
