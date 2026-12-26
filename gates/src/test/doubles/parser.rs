use gate::checks::application::parser::Parser;
use gate::checks::domain::product::Facts;
use gate::checks::domain::shared::ReadError;

pub struct SilentParser;

impl Parser for SilentParser {
    fn facts(&self, _text: &str) -> Result<Facts, ReadError> {
        Ok(Facts::default())
    }
}
