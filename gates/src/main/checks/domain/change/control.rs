use super::{Finding, Parts, Violation};

const LIST: &str = "control-paths";

pub fn check(parts: &Parts) -> Vec<Violation> {
    let lines = parts.control.iter();
    let entries: Vec<&str> = lines.filter_map(|line| entry(line)).collect();
    if entries.is_empty() {
        let message = "no control paths listed on the base";
        return vec![finding(Stopped {
            path: LIST,
            message,
        })];
    }
    let entries = &entries;
    let paths = parts.paths.iter();
    let touched = paths.filter(|path| is_listed(Listing { path, entries }));
    touched.map(|path| changed(path)).collect()
}

fn changed(path: &str) -> Violation {
    let message = "control path changed";
    finding(Stopped { path, message })
}

fn entry(line: &str) -> Option<&str> {
    let text = line.trim();
    (!text.is_empty() && !text.starts_with('#')).then_some(text)
}

pub(super) struct Listing<'held> {
    pub(super) path: &'held str,
    pub(super) entries: &'held [&'held str],
}

pub(super) fn is_listed(asked: Listing<'_>) -> bool {
    let Listing { path, entries } = asked;
    entries.iter().any(|listed| {
        let inside = listed.ends_with('/') && path.starts_with(listed);
        inside || path == *listed
    })
}

struct Stopped<'held> {
    path: &'held str,
    message: &'held str,
}

fn finding(found: Stopped<'_>) -> Violation {
    let Stopped { path, message } = found;
    let found = Finding {
        path,
        message: message.to_string(),
    };
    found.under("CTL-1")
}
