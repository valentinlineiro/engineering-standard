use crate::checks::domain::change::Change;
use crate::checks::domain::shared::ReadError;

pub trait Changes {
    fn since(&self, base: &str) -> Result<Change, ReadError>;
    /// The lines of `exceptions` the base of the change held.
    fn standing(&self, base: &str) -> Result<Vec<String>, ReadError>;
}
