use crate::checks::domain::product::{Facts, Unit};
use crate::checks::domain::shared::ReadError;

/// What the adapter of a language does for the checks.
pub trait Language {
    fn facts(&self, text: &str) -> Result<Facts, ReadError>;
    /// The paths of the units its formatter would change.
    fn unformatted(&self, units: &[Unit]) -> Result<Vec<String>, ReadError>;
}
