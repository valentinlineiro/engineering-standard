mod control;
mod declared;
mod immutable;
mod intent;
mod size;
mod unproven;

pub use declared::{Amended, Declaration, Recorded};
pub use size::Size;

use super::shared::{Finding, Report, Violation, is_declaration, is_source};

pub struct Record {
    pub path: String,
    pub before: String,
    pub after: Option<String>,
}

/// The records a change touches: decisions the base holds, and the change
/// records it adds or amends.
#[derive(Default)]
pub struct Records {
    pub decisions: Vec<Record>,
    pub declarations: Vec<Declaration>,
    pub amended: Vec<Amended>,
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

    /// The violations of a change that no test comes with.
    pub fn unproven(&self) -> Report {
        Report {
            violations: unproven::check(&self.parts),
        }
    }

    pub fn escalations(&self) -> Report {
        Report {
            violations: control::check(&self.parts),
        }
    }

    pub fn recorded(&self) -> Recorded<'_> {
        Recorded::new(&self.parts)
    }
}
