use super::Unit;
use crate::checks::domain::shared::{Finding, Report, Violation};

const SHOULD: &str = "should";
const WHEN: &str = "When";

/// TST-3: a test a macro makes without a name has no title to judge.
pub fn titles(units: &[Unit]) -> Report {
    Report {
        violations: units.iter().flat_map(judged).collect(),
    }
}

fn judged(unit: &Unit) -> Vec<Violation> {
    let named = unit
        .facts
        .tests
        .titles
        .iter()
        .chain(&unit.facts.tests.cases);
    let wrong = named.filter(|title| !title.is_empty() && !is_told(title));
    let found = wrong.map(|title| {
        let message = format!("`{title}` is not shouldXWhenY");
        Finding {
            path: &unit.path,
            message,
        }
        .under("TST-3")
    });
    found.collect()
}

/// `^should[A-Z]\w*When[A-Z]\w*$`
fn is_told(title: &str) -> bool {
    let words = title
        .chars()
        .all(|letter| letter.is_alphanumeric() || letter == '_');
    let rest = title.strip_prefix(SHOULD).filter(|rest| starts_upper(rest));
    words && rest.is_some_and(asks_when)
}

/// A `When` after the first letter, followed by what was given.
fn asks_when(rest: &str) -> bool {
    let after_first = rest.char_indices().skip(1);
    let mut tails = after_first.filter_map(|(at, _)| rest[at..].strip_prefix(WHEN));
    tails.any(starts_upper)
}

fn starts_upper(text: &str) -> bool {
    text.chars()
        .next()
        .is_some_and(|letter| letter.is_ascii_uppercase())
}
