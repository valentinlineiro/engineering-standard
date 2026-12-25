use crate::checks::domain::product::Unit;
use crate::checks::domain::shared::ReadError;

pub trait Formatter {
    /// The paths of the units the formatter of their language would change.
    fn unformatted(&self, units: &[Unit]) -> Result<Vec<String>, ReadError>;
}
