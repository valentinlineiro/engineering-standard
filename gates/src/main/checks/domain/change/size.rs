use super::{Finding, Parts, Violation};

const LIMIT: usize = 1000;
const LISTS: [&str; 2] = ["pending-rules", "exceptions"];
const RECORDS: &str = "changes/";
const MARKDOWN: &str = ".md";

/// The lines a change adds and removes in one file.
pub struct Size {
    pub path: String,
    pub lines: usize,
}

/// The change record and the lists a migration keeps are not part of its size.
fn is_counted(path: &str) -> bool {
    let is_record = path.starts_with(RECORDS) && !path.ends_with(MARKDOWN);
    !is_record && !LISTS.contains(&path)
}

pub fn check(parts: &Parts) -> Vec<Violation> {
    let counted = parts.sizes.iter().filter(|size| is_counted(&size.path));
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
