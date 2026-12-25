use super::{Unit, declares_only};
use crate::checks::domain::shared::{Finding, Report};

const PATTERNS: &str = include_str!("../../../../../../adapters/rust/layout");
const RESERVED: [&str; 7] = [
    "application",
    "catalogs",
    "composition",
    "domain",
    "infrastructure",
    "main",
    "shared",
];

/// LAY-1: a source unit under `src/` that no layout path holds.
pub fn layout(units: &[Unit]) -> Report {
    let judged = units.iter().filter(|unit| unit.name.starts_with("src/"));
    let outside = judged.filter(|unit| !declares_only(&unit.text) && !is_placed(&unit.name));
    let violations = outside.map(|unit| {
        let message = "outside the layout".to_string();
        Finding {
            path: &unit.path,
            message,
        }
        .under("LAY-1")
    });
    Report {
        violations: violations.collect(),
    }
}

fn is_placed(name: &str) -> bool {
    let segments: Vec<&str> = name.split('/').collect();
    let patterns = PATTERNS.lines().filter(|line| !line.starts_with('#'));
    patterns
        .map(|pattern| pattern.split('/').collect::<Vec<_>>())
        .any(|pattern| matches((&pattern, &segments)))
}

fn matches(asked: (&[&str], &[&str])) -> bool {
    let (pattern, segments) = asked;
    let Some((wanted, pattern)) = pattern.split_first() else {
        return segments.is_empty();
    };
    if *wanted == "**" {
        return !segments.is_empty();
    }
    let Some((segment, segments)) = segments.split_first() else {
        return false;
    };
    let fits = match *wanted {
        "*" => true,
        "<name>" => !RESERVED.contains(segment),
        literal => literal == *segment,
    };
    fits && matches((pattern, segments))
}
