use crate::checks::domain::coverage::Book;
use crate::checks::domain::shared::ReadError;

pub struct Asked {
    pub phase: String,
    pub base: Option<String>,
    /// When the run was triggered, in seconds since the epoch.
    pub triggered: Option<u64>,
}

pub trait Rulebook {
    fn book(&self, asked: &Asked) -> Result<Book, ReadError>;
}
