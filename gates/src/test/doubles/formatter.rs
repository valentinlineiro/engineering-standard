use gate::checks::application::formatter::Formatter;
use gate::checks::domain::product::Unit;
use gate::checks::domain::shared::ReadError;

pub struct SilentFormatter;

impl Formatter for SilentFormatter {
    fn unformatted(&self, _units: &[Unit]) -> Result<Vec<String>, ReadError> {
        Ok(Vec::new())
    }
}
