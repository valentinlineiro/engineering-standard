use crate::checks::domain::product::{Discarded, Unit};
use crate::checks::domain::shared::ReadError;

/// What reads the compiled product of a language.
pub trait Linter {
    /// Where the units discard an error.
    fn discarded(&self, units: &[Unit]) -> Result<Vec<Discarded>, ReadError>;
}
