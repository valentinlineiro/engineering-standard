use gate::checks::application::changes::Changes;
use gate::checks::domain::agents::{Environments, Named};
use gate::checks::domain::change::{Change, Parts, Records, Size};
use gate::checks::domain::shared::ReadError;

pub struct UnreadableChanges;

impl Changes for UnreadableChanges {
    fn since(&self, _base: &str) -> Result<Change, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }

    fn components(&self) -> Result<Vec<Named>, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }

    fn environments(&self, _base: &str) -> Result<Environments, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }

    fn standing(&self, _base: &str) -> Result<Vec<String>, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }
}

/// A change of which only the size of each file is stated, over a base that
/// already held these lines of `exceptions`.
pub struct StatedChanges {
    pub sizes: Vec<Size>,
    pub standing: Vec<String>,
}

impl Changes for StatedChanges {
    fn since(&self, _base: &str) -> Result<Change, ReadError> {
        Ok(Change::new(Parts {
            paths: Vec::new(),
            records: Records::default(),
            control: Vec::new(),
            sizes: self.sizes.clone(),
        }))
    }

    fn components(&self) -> Result<Vec<Named>, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }

    fn environments(&self, _base: &str) -> Result<Environments, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }

    fn standing(&self, _base: &str) -> Result<Vec<String>, ReadError> {
        Ok(self.standing.clone())
    }
}
