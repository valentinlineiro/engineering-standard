use super::changes::Changes;
use crate::checks::domain::shared::{ReadError, Report};

pub struct CheckControl {
    changes: Box<dyn Changes>,
}

impl CheckControl {
    pub fn new(changes: Box<dyn Changes>) -> Self {
        Self { changes }
    }

    pub fn run(&self, base: &str) -> Result<Report, ReadError> {
        Ok(self.changes.since(base)?.escalations())
    }
}
