use crate::checks::domain::change::Change;
use crate::checks::domain::shared::ReadError;

pub trait Changes {
    fn since(&self, base: &str) -> Result<Change, ReadError>;
}
