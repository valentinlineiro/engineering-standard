use crate::checks::domain::coverage::Book;
use crate::checks::domain::shared::ReadError;

pub struct Asked {
    pub phase: String,
    pub base: Option<String>,
}

pub trait Rulebook {
    fn book(&self, asked: &Asked) -> Result<Book, ReadError>;
}
