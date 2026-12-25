use gate::checks::application::language::Language;
use gate::checks::domain::product::{Facts, Unit};
use gate::checks::domain::shared::ReadError;

pub struct SilentLanguage;

impl Language for SilentLanguage {
    fn facts(&self, _text: &str) -> Result<Facts, ReadError> {
        Ok(Facts::default())
    }

    fn unformatted(&self, _units: &[Unit]) -> Result<Vec<String>, ReadError> {
        Ok(Vec::new())
    }
}
