use crate::checks::domain::change::Outcome;
use crate::checks::domain::shared::ReadError;

/// What runs the tests of a product.
pub trait Runner {
    /// Every test of the product as it ran on the committed tree.
    fn ran(&self, product: &str) -> Result<Vec<Outcome>, ReadError>;
}
