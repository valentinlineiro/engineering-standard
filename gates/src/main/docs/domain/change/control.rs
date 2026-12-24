use super::{Finding, Parts, Violation};

const LIST: &str = "control-paths";

pub fn check(parts: &Parts) -> Vec<Violation> {
    let entries: Vec<&str> = parts
        .control
        .iter()
        .filter_map(|line| entry(line))
        .collect();
    if entries.is_empty() {
        return vec![finding((LIST, "no control paths listed on the base"))];
    }
    let touched = parts
        .paths
        .iter()
        .filter(|path| is_listed((path, &entries)));
    touched
        .map(|path| finding((path, "control path changed")))
        .collect()
}

fn entry(line: &str) -> Option<&str> {
    let text = line.trim();
    (!text.is_empty() && !text.starts_with('#')).then_some(text)
}

fn is_listed(asked: (&str, &[&str])) -> bool {
    let (path, entries) = asked;
    entries.iter().any(|listed| {
        let inside = listed.ends_with('/') && path.starts_with(listed);
        inside || path == *listed
    })
}

fn finding(found: (&str, &str)) -> Violation {
    let (path, message) = found;
    let found = Finding {
        path,
        message: message.to_string(),
    };
    found.under("CTL-1")
}
