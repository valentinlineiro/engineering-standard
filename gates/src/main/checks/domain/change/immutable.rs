use super::{Finding, Parts, Record, Violation};
use crate::checks::domain::shared::{is_date, is_digits};

const FENCE: &str = "\n---";
const REPLACED: &str = "superseded by ADR-";

struct Version<'held> {
    status: String,
    dates: Vec<&'held str>,
    rest: Vec<&'held str>,
}

pub fn check(parts: &Parts) -> Vec<Violation> {
    parts.records.iter().filter_map(broken).collect()
}

fn broken(record: &Record) -> Option<Violation> {
    let before = version(&record.before);
    if !before.status.starts_with("accepted") {
        return None;
    }
    let Some(text) = record.after.as_ref() else {
        return Some(finding(Broken {
            record,
            message: "accepted record deleted or renamed",
        }));
    };
    let kept = text == &record.before;
    let allowed = kept
        || retired(Versions {
            before: &before,
            after: &version(text),
        });
    (!allowed).then(|| {
        finding(Broken {
            record,
            message: "accepted record edited",
        })
    })
}

struct Broken<'held> {
    record: &'held Record,
    message: &'held str,
}

fn finding(found: Broken<'_>) -> Violation {
    let Broken { record, message } = found;
    let found = Finding {
        path: &record.path,
        message: message.to_string(),
    };
    found.under("DOC-5")
}

struct Versions<'held> {
    before: &'held Version<'held>,
    after: &'held Version<'held>,
}

fn retired(versions: Versions<'_>) -> bool {
    let Versions { before, after } = versions;
    let status = after.status.as_str();
    let number = status.strip_prefix(&REPLACED.to_lowercase());
    let replaced = number.is_some_and(|digits| !digits.is_empty() && is_digits(digits));
    let dated = after.dates == before.dates || is_one_date(&after.dates);
    before.rest == after.rest && dated && (status == "deprecated" || replaced)
}

fn is_one_date(lines: &[&str]) -> bool {
    let [line] = lines else { return false };
    is_date(line.trim_start_matches("date:").trim())
}

fn version(text: &str) -> Version<'_> {
    let split = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once(FENCE));
    let (front, body) = split.unwrap_or(("", text));
    let value = front.lines().find_map(|line| line.strip_prefix("status:"));
    let status = value.unwrap_or_default().trim().trim_matches(['"', '\'']);
    let others = front.lines().filter(|line| !is_retirement_key(line));
    Version {
        status: status.to_lowercase(),
        dates: front
            .lines()
            .filter(|line| line.starts_with("date:"))
            .collect(),
        rest: others.chain(body.lines()).collect(),
    }
}

fn is_retirement_key(line: &str) -> bool {
    line.starts_with("status:") || line.starts_with("date:")
}
