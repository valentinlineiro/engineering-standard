use super::{Finding, Parts, Violation, is_declaration};

const LIMIT: usize = 1000;
const LISTS: [&str; 2] = ["pending-rules", "exceptions"];

/// The lines a change adds and removes in one file.
#[derive(Clone)]
pub struct Size {
    pub path: String,
    pub lines: usize,
    /// Whether the change creates the file.
    pub added: bool,
    /// Whether the change removes it.
    pub deleted: bool,
}

fn is_under_records(size: &Size) -> bool {
    size.added && is_declaration(&size.path)
}

/// The change record: the one file the change adds under `changes/`. With more
/// than one, none of them is it.
fn record(sizes: &[Size]) -> Option<&str> {
    let mut added = sizes.iter().filter(|size| is_under_records(size));
    let first = added.next()?;
    added.next().is_none().then_some(first.path.as_str())
}

/// The change record and the lists a migration keeps are not part of its size.
pub fn check(parts: &Parts) -> Vec<Violation> {
    let record = record(&parts.sizes);
    let counted = parts.sizes.iter().filter(|size| {
        let path = size.path.as_str();
        record != Some(path) && !LISTS.contains(&path)
    });
    let total: usize = counted.map(|size| size.lines).sum();
    if total <= LIMIT {
        return Vec::new();
    }
    let found = Finding {
        path: ".",
        message: format!("{total} lines, limit {LIMIT}"),
    };
    vec![found.under("FLOW-1")]
}
