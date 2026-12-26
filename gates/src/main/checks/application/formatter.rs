use crate::checks::domain::product::Unit;
use crate::checks::domain::shared::ReadError;

/// The formatter of a language.
pub trait Formatter {
    /// The paths of the units it would change.
    fn unformatted(&self, units: &[Unit]) -> Result<Vec<String>, ReadError>;
}
