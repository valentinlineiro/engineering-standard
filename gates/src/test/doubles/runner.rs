use gate::checks::application::runner::{Runner, Unfixed};
use gate::checks::domain::change::{Outcome, Rerun};
use gate::checks::domain::shared::ReadError;

pub struct SilentRunner;

impl Runner for SilentRunner {
    fn ran(&self, _product: &str) -> Result<Vec<Outcome>, ReadError> {
        Ok(Vec::new())
    }

    fn without(&self, _unfixed: Unfixed<'_>) -> Result<Rerun, ReadError> {
        Ok(Rerun {
            ran: Vec::new(),
            unbuilt: None,
        })
    }
}
