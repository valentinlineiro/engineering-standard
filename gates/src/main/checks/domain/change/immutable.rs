use super::{Finding, Parts, Record, Violation};

const FENCE: &str = "\n---";
const REPLACED: &str = "superseded by ADR-";

struct Version<'a> {
    status: String,
    dates: Vec<&'a str>,
    rest: Vec<&'a str>,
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
        return Some(finding((record, "accepted record deleted or renamed")));
    };
    let kept = text == &record.before;
    let allowed = kept || retired((&before, &version(text)));
    (!allowed).then(|| finding((record, "accepted record edited")))
}

fn finding(found: (&Record, &str)) -> Violation {
    let (record, message) = found;
    let found = Finding {
        path: &record.path,
        message: message.to_string(),
    };
    found.under("DOC-5")
}

fn retired(versions: (&Version, &Version)) -> bool {
    let (before, after) = versions;
    let status = after.status.as_str();
    let number = status.strip_prefix(&REPLACED.to_lowercase());
    let replaced = number.is_some_and(|digits| !digits.is_empty() && is_digits(digits));
    let dated = after.dates == before.dates || is_one_date(&after.dates);
    before.rest == after.rest && dated && (status == "deprecated" || replaced)
}

fn is_digits(text: &str) -> bool {
    text.chars().all(|digit| digit.is_ascii_digit())
}

fn is_one_date(lines: &[&str]) -> bool {
    let [line] = lines else { return false };
    let value = line.trim_start_matches("date:").trim();
    let parts: Vec<&str> = value.split('-').collect();
    parts.iter().map(|part| part.len()).eq([4, 2, 2]) && parts.iter().all(|part| is_digits(part))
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
