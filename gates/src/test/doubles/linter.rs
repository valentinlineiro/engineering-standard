use gate::checks::application::linter::Linter;
use gate::checks::domain::product::{Discarded, Unit};
use gate::checks::domain::shared::ReadError;

pub struct SilentLinter;

impl Linter for SilentLinter {
    fn discarded(&self, _units: &[Unit]) -> Result<Vec<Discarded>, ReadError> {
        Ok(Vec::new())
    }
}
