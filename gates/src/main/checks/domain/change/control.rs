use super::{Finding, Parts, Violation};

const LIST: &str = "control-paths";

pub fn check(parts: &Parts) -> Vec<Violation> {
    let entries: Vec<&str> = parts
        .control
        .iter()
        .filter_map(|line| entry(line))
        .collect();
    if entries.is_empty() {
        return vec![finding(Stopped {
            path: LIST,
            message: "no control paths listed on the base",
        })];
    }
    let touched = parts.paths.iter().filter(|path| {
        is_listed(Listing {
            path,
            entries: &entries,
        })
    });
    touched
        .map(|path| {
            finding(Stopped {
                path,
                message: "control path changed",
            })
        })
        .collect()
}

fn entry(line: &str) -> Option<&str> {
    let text = line.trim();
    (!text.is_empty() && !text.starts_with('#')).then_some(text)
}

struct Listing<'held> {
    path: &'held str,
    entries: &'held [&'held str],
}

fn is_listed(asked: Listing<'_>) -> bool {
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
