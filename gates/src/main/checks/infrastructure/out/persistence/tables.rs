use super::git::unreadable;
use crate::checks::domain::coverage::{Entry, PHASES, Rule};
use crate::checks::domain::shared::{ReadError, is_date, is_digits};
use std::collections::HashSet;

const HEADER: [&str; 3] = ["id", "class", "phase"];
const SEPARATED: usize = 2;

/// The rows of every table whose header starts `id | class | phase`.
/// A rule row anywhere else is an error: it would be a rule nothing reports.
pub fn rules(text: &str) -> Result<Vec<Rule>, ReadError> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let tables = lines.split(|line| !line.starts_with('|'));
    let (listing, others): (Vec<&[&str]>, Vec<&[&str]>) =
        tables.partition(|table| table.first().is_some_and(|head| is_header(head)));
    let mut outside = others.into_iter().flatten();
    if let Some(row) = outside.find(|row| cells(row).next().is_some_and(is_id)) {
        return Err(unreadable(format!("rule row outside a rule table: {row}")));
    }
    let rows = listing
        .into_iter()
        .flat_map(|table| table.iter().skip(SEPARATED));
    rows.map(|row| rule(row)).collect()
}

fn is_id(cell: &str) -> bool {
    let Some((name, number)) = cell.split_once('-') else {
        return false;
    };
    let named = name.starts_with(|first: char| first.is_ascii_uppercase());
    let spelled = name
        .chars()
        .all(|kept| kept.is_ascii_uppercase() || kept.is_ascii_digit());
    named && spelled && !number.is_empty() && is_digits(number)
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
    let mut found = cells(row);
    HEADER.iter().all(|name| {
        found
            .next()
            .is_some_and(|cell| cell.eq_ignore_ascii_case(name))
    })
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
