mod control;
mod declared;
mod immutable;
mod intent;
mod size;

pub use declared::Declaration;
pub use size::Size;

use super::shared::{Finding, ReadError, Report, Violation, is_declaration, is_source};

pub struct Record {
    pub path: String,
    pub before: String,
    pub after: Option<String>,
}

/// The records a change touches: decisions the base holds, and the change
/// records it adds.
#[derive(Default)]
pub struct Records {
    pub decisions: Vec<Record>,
    pub declarations: Vec<Declaration>,
}

pub struct Parts {
    pub paths: Vec<String>,
    pub records: Records,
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

    /// The violations of the change record's form.
    pub fn declared(&self) -> Report {
        Report {
            violations: declared::check(&self.parts),
        }
    }

    pub fn strays(&self) -> Result<Report, ReadError> {
        let violations = declared::strays(&self.parts)?;
        Ok(Report { violations })
    }
}
