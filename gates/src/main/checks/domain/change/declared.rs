use super::control::{self, Listing, is_listed};
use super::{Finding, Parts, Violation};
use crate::checks::domain::shared::{ReadError, unreadable};

const FOLDER: &str = "changes/";

/// What a change record states, as far as the rules on its form read it.
pub struct Declaration {
    pub path: String,
    /// Why the file is not a whole record.
    pub faults: Vec<String>,
    pub scope: Vec<String>,
    /// Whether it names the decision of intent it needs.
    pub decision: bool,
}

/// LOOP-1 and LOOP-3.
pub fn check(parts: &Parts) -> Vec<Violation> {
    let declarations = parts.records.declarations.as_slice();
    let mut found = match declarations {
        [] => vec![lacking("no change record".to_string())],
        [only] => faults(only),
        more => vec![lacking(format!("{} change records, not one", more.len()))],
    };
    let decided = matches!(declarations, [only] if only.decision);
    if !decided && !control::check(parts).is_empty() {
        found.push(undecided());
    }
    found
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

fn undecided() -> Violation {
    let found = Finding {
        path: FOLDER,
        message: "escalated, and no record names the decision".to_string(),
    };
    found.under("LOOP-3")
}

/// WF-2: the changed files the scope does not cover. The record always is.
pub fn strays(parts: &Parts) -> Result<Vec<Violation>, ReadError> {
    let [declared] = parts.records.declarations.as_slice() else {
        return Err(unreadable("no change record states a scope"));
    };
    if declared.scope.is_empty() {
        return Err(unreadable("no change record states a scope"));
    }
    let entries: Vec<&str> = declared.scope.iter().map(String::as_str).collect();
    let entries = &entries;
    let changed = parts.paths.iter().filter(|path| **path != declared.path);
    let outside = changed.filter(|path| !is_listed(Listing { path, entries }));
    Ok(outside.map(|path| outside_scope(path)).collect())
}

fn outside_scope(path: &str) -> Violation {
    let message = "outside the scope of the change record".to_string();
    Finding { path, message }.under("WF-2")
}
