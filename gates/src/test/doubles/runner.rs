use gate::checks::application::runner::Runner;
use gate::checks::domain::change::Outcome;
use gate::checks::domain::shared::ReadError;

pub struct SilentRunner;

impl Runner for SilentRunner {
    fn ran(&self, _product: &str) -> Result<Vec<Outcome>, ReadError> {
        Ok(Vec::new())
    }
}
