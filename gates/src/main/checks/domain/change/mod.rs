mod control;
mod immutable;
mod intent;
mod size;

pub use size::Size;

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
    pub sizes: Vec<Size>,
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

    /// The violations of the size limit.
    pub fn oversize(&self) -> Report {
        Report {
            violations: size::check(&self.parts),
        }
    }

    pub fn escalations(&self) -> Report {
        Report {
            violations: control::check(&self.parts),
        }
    }
}
