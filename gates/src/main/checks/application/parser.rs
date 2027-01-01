use crate::checks::domain::product::Facts;
use crate::checks::domain::shared::ReadError;

/// What reads the source of a language for the checks.
pub trait Parser: Sync {
    fn facts(&self, text: &str) -> Result<Facts, ReadError>;
}
