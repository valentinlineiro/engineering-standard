use super::control;
use super::{Criterion, Finding, Parts, Report, Violation};
use crate::checks::domain::shared::{Listing, ReadError, is_listed, unreadable};

const FOLDER: &str = "changes/";

/// What a change record states, as far as the rules on its form read it.
pub struct Declaration {
    pub path: String,
    /// Why the file is not a whole record.
    pub faults: Vec<String>,
    pub claims: Claims,
}

/// What a record says of its change.
#[derive(Default)]
pub struct Claims {
    pub scope: Vec<String>,
    /// Whether it names the decision of intent it needs.
    pub decision: bool,
    /// Whether its source is marked `defect`.
    pub defect: bool,
    pub done: Vec<Criterion>,
}

/// A change record of the base that the change edits, renames or deletes.
pub struct Amended {
    pub path: String,
    /// Whether it is still a record with the same evidence and `replaces`.
    pub kept: bool,
}

/// The change record of a change, judged.
pub struct Recorded<'held> {
    pub(super) parts: &'held Parts,
}

impl<'held> Recorded<'held> {
    pub(super) fn new(parts: &'held Parts) -> Self {
        Self { parts }
    }

    /// LOOP-1, LOOP-3 and LOOP-5.
    pub fn form(&self) -> Report {
        let declarations = self.parts.records.declarations.as_slice();
        let mut violations = match declarations {
            [] => vec![lacking("no change record".to_string())],
            [only] => faults(only),
            more => vec![lacking(format!("{} change records, not one", more.len()))],
        };
        let decided = matches!(declarations, [only] if only.claims.decision);
        if !decided && !control::check(self.parts).is_empty() {
            violations.push(undecided());
        }
        violations.extend(self.parts.records.amended.iter().map(rewritten));
        Report { violations }
    }

    /// WF-2: the changed files the scope does not cover. The record always is.
    pub fn scope(&self) -> Result<Report, ReadError> {
        let unstated = || unreadable("no change record states a scope");
        let [declared] = self.parts.records.declarations.as_slice() else {
            return Err(unstated());
        };
        if declared.claims.scope.is_empty() {
            return Err(unstated());
        }
        let entries: Vec<&str> = declared.claims.scope.iter().map(String::as_str).collect();
        let entries = &entries;
        let paths = self.parts.paths.iter();
        let changed = paths.filter(|path| **path != declared.path);
        let outside = changed.filter(|path| !is_listed(Listing { path, entries }));
        Ok(Report {
            violations: outside.map(|path| outside_scope(path)).collect(),
        })
    }
}

fn lacking(message: String) -> Violation {
    let path = FOLDER;
    Finding { path, message }.under("LOOP-1")
}

fn faults(declaration: &Declaration) -> Vec<Violation> {
    let path = declaration.path.as_str();
    let faults = declaration.faults.iter().cloned();
    let found = faults.map(|message| Finding { path, message }.under("LOOP-1"));
    found.collect()
}

/// Only a record that keeps its proof names a subject a line can except.
fn rewritten(amended: &Amended) -> Violation {
    let path = amended.path.as_str();
    let message = "a change record of the base is edited, renamed or deleted".to_string();
    let found = Finding { path, message }.under("LOOP-5");
    if !amended.kept {
        return found;
    }
    Violation {
        subject: amended.path.clone(),
        ..found
    }
}

fn undecided() -> Violation {
    let found = Finding {
        path: FOLDER,
        message: "escalated, and no record names the decision".to_string(),
    };
    found.under("LOOP-3")
}

fn outside_scope(path: &str) -> Violation {
    let message = "outside the scope of the change record".to_string();
    Finding { path, message }.under("WF-2")
}
