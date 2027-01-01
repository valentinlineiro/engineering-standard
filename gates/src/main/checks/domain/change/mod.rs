mod cited;
mod control;
mod declared;
mod immutable;
mod intent;
mod proven;
mod rerun;
mod size;
mod unproven;
mod unseen;

pub use cited::{Criterion, Found, Outcome, Target, module};
pub use declared::{Amended, Claims, Declaration, Recorded};
pub use proven::Run;
pub use rerun::{Fix, Rerun};
pub use size::Size;
pub use unseen::{Unfixing, unseen};

use super::shared::{Finding, Report, Violation, is_declaration, is_fixture, is_source};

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
        let violations = [
            immutable::check(&self.parts),
            intent::check(&self.parts),
            unproven::check(&self.parts),
        ];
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

    pub fn recorded(&self) -> Recorded<'_> {
        Recorded::new(&self.parts)
    }
}
