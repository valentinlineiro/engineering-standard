use crate::docs::domain::change::Change;
use crate::docs::domain::shared::ReadError;

pub trait Changes {
    fn since(&self, base: &str) -> Result<Change, ReadError>;
}
