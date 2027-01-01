use crate::checks::domain::change::{Fix, Outcome, Rerun};
use crate::checks::domain::shared::ReadError;

/// A run of the tests without a fix, and the base to take the code from.
pub struct Unfixed<'held> {
    pub base: &'held str,
    pub fix: Fix<'held>,
}

/// What runs the tests of a product.
pub trait Runner {
    /// Every test of the product as it ran on the committed tree.
    fn ran(&self, product: &str) -> Result<Vec<Outcome>, ReadError>;
    /// The tests again, with the folders of the fix as the base has them.
    fn without(&self, unfixed: Unfixed<'_>) -> Result<Rerun, ReadError>;
}
