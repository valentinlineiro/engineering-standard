use gate::checks::application::rulebook::{Asked, Rulebook};
use gate::checks::domain::coverage::{Book, Rule};
use gate::checks::domain::shared::ReadError;

pub struct OneRulebook;

impl Rulebook for OneRulebook {
    fn book(&self, _asked: &Asked) -> Result<Book, ReadError> {
        Ok(Book {
            rules: vec![Rule {
                id: "DOC-5".to_string(),
                class: "A".to_string(),
                phase: "pr".to_string(),
            }],
            base_rules: Vec::new(),
            pending: Vec::new(),
            base_pending: None,
        })
    }
}

pub struct UnreadableRulebook;

impl Rulebook for UnreadableRulebook {
    fn book(&self, _asked: &Asked) -> Result<Book, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }
}
