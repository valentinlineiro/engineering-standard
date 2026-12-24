mod control;
mod immutable;
mod intent;

use super::shared::{Finding, Report, Violation, is_source};

pub struct Record {
    pub path: String,
    pub before: String,
    pub after: Option<String>,
}

pub struct Parts {
    pub paths: Vec<String>,
    pub records: Vec<Record>,
    pub control: Vec<String>,
}

pub struct Change {
    parts: Parts,
}

impl Change {
    pub fn new(parts: Parts) -> Self {
        Self { parts }
    }

    pub fn check(&self) -> Report {
        let violations = [immutable::check(&self.parts), intent::check(&self.parts)];
        Report {
            violations: violations.concat(),
        }
    }

    pub fn escalations(&self) -> Report {
        Report {
            violations: control::check(&self.parts),
        }
    }
}
