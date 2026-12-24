use super::git::unreadable;
use crate::checks::domain::coverage::{Entry, Rule};
use crate::checks::domain::shared::{ReadError, is_date};
use std::collections::HashSet;

const HEADER: [&str; 3] = ["id", "class", "phase"];
const PHASES: [&str; 6] = ["hook", "pr", "rc", "release", "ship", "nightly"];
const SEPARATED: usize = 2;

/// The rows of every table whose header starts `id | class | phase`.
pub fn rules(text: &str) -> Result<Vec<Rule>, ReadError> {
    let lines: Vec<&str> = text.lines().collect();
    let tables = lines.split(|line| !line.starts_with('|'));
    let listing = tables.filter(|table| table.first().is_some_and(|head| is_header(head)));
    listing
        .flat_map(|table| table.iter().skip(SEPARATED))
        .map(|row| rule(row))
        .collect()
}

pub fn unique(rules: Vec<Rule>) -> Result<Vec<Rule>, ReadError> {
    let mut seen = HashSet::new();
    let repeated = rules.iter().find(|rule| !seen.insert(rule.id.as_str()));
    match repeated {
        Some(rule) => Err(unreadable(format!("repeated rule: {}", rule.id))),
        None => Ok(rules),
    }
}

/// The lines of `pending-rules`: an id and a date; `#` starts a comment.
pub fn entries(text: &str) -> Result<Vec<Entry>, ReadError> {
    let lines = text.lines().map(str::trim);
    let listed = lines.filter(|line| !line.is_empty() && !line.starts_with('#'));
    let found: Vec<Entry> = listed.map(entry).collect::<Result<_, _>>()?;
    let mut seen = HashSet::new();
    let repeated = found.iter().find(|entry| !seen.insert(entry.id.as_str()));
    match repeated {
        Some(entry) => Err(unreadable(format!("repeated pending rule: {}", entry.id))),
        None => Ok(found),
    }
}

fn cells(row: &str) -> impl Iterator<Item = &str> {
    row.split('|').skip(1).map(str::trim)
}

fn is_header(row: &str) -> bool {
    cells(row).take(HEADER.len()).eq(HEADER)
}

fn rule(row: &str) -> Result<Rule, ReadError> {
    let mut found = cells(row).map(str::to_string);
    let id = found.next().unwrap_or_default();
    let class = found.next().unwrap_or_default();
    let phase = found.next().unwrap_or_default();
    if !PHASES.contains(&phase.as_str()) {
        return Err(unreadable(format!("unknown phase in rule {id}")));
    }
    Ok(Rule { id, class, phase })
}

fn entry(line: &str) -> Result<Entry, ReadError> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        [id, until] if is_date(until) => Ok(Entry {
            id: id.to_string(),
            until: until.to_string(),
        }),
        _ => Err(unreadable(format!("malformed pending line: {line}"))),
    }
}
