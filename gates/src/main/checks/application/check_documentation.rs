use super::repository::Repository;
use crate::checks::domain::snapshot::{ReadError, Report};

pub struct CheckDocumentation {
    repository: Box<dyn Repository>,
}

impl CheckDocumentation {
    pub fn new(repository: Box<dyn Repository>) -> Self {
        Self { repository }
    }

    pub fn run(&self) -> Result<Report, ReadError> {
        Ok(self.repository.snapshot()?.check())
    }
}
