use gate::checks::application::changes::Changes;
use gate::checks::domain::agents::Environments;
use gate::checks::domain::change::{Change, Parts, Records, Size};
use gate::checks::domain::shared::ReadError;

pub struct UnreadableChanges;

impl Changes for UnreadableChanges {
    fn since(&self, _base: &str) -> Result<Change, ReadError> {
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
        Ok(Vec::new())
    }
}

/// A change of which only the size of each file is stated.
pub struct StatedChanges(pub Vec<(String, usize)>);

impl Changes for StatedChanges {
    fn since(&self, _base: &str) -> Result<Change, ReadError> {
        let sizes = self.0.iter().map(|(path, lines)| Size {
            path: path.clone(),
            lines: *lines,
            added: false,
        });
        Ok(Change::new(Parts {
            paths: Vec::new(),
            records: Records::default(),
            control: Vec::new(),
            sizes: sizes.collect(),
        }))
    }

    fn environments(&self, _base: &str) -> Result<Environments, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }

    fn standing(&self, _base: &str) -> Result<Vec<String>, ReadError> {
        Ok(Vec::new())
    }
}

/// A change of nothing whose base already held these lines of `exceptions`.
pub struct SettledChanges(pub Vec<String>);

impl Changes for SettledChanges {
    fn since(&self, _base: &str) -> Result<Change, ReadError> {
        StatedChanges(Vec::new()).since("base")
    }

    fn environments(&self, _base: &str) -> Result<Environments, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }

    fn standing(&self, _base: &str) -> Result<Vec<String>, ReadError> {
        Ok(self.0.clone())
    }
}
