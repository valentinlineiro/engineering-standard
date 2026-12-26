use super::{Mark, Marks, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

const PRODUCTION: &str = "src/main/";
const TESTS: &str = "src/test/";
const UNIT_TESTS: &str = "src/test/unit/";

/// A rule, what it says of a mark, and which marks of which units it judges.
struct Judged {
    rule: &'static str,
    fault: &'static str,
    applies: fn(&Unit) -> bool,
    marks: fn(&Marks) -> &[Mark],
}

const RULES: [Judged; 4] = [
    Judged {
        rule: "SUP-1",
        fault: "suppresses a check",
        applies: |_| true,
        marks: |found| &found.suppressions,
    },
    Judged {
        rule: "TST-8",
        fault: "skips a test",
        applies: is_tested,
        marks: |found| &found.skips,
    },
    Judged {
        rule: "MAG-1",
        fault: "has no name",
        applies: |unit| unit.name().starts_with(PRODUCTION),
        marks: |found| &found.literals,
    },
    Judged {
        rule: "UT-4",
        fault: "is logic in a unit test",
        applies: |unit| unit.name().starts_with(UNIT_TESTS),
        marks: |found| &found.logic,
    },
];

/// SUP-1, TST-8, MAG-1 and UT-4.
pub fn marks(units: &[Unit]) -> Report {
    Report {
        violations: units.iter().flat_map(judged).collect(),
    }
}

fn judged(unit: &Unit) -> Vec<Violation> {
    let applying = RULES.iter().filter(|judged| (judged.applies)(unit));
    let found = applying.flat_map(|judged| {
        let marks = (judged.marks)(&unit.facts.marks).iter();
        marks.map(move |mark| {
            violation(Broken {
                judged,
                path: &unit.path,
                mark,
            })
        })
    });
    found.collect()
}

fn is_tested(unit: &Unit) -> bool {
    let tests = &unit.facts.tests;
    unit.name().starts_with(TESTS) || !tests.titles.is_empty() || tests.documented
}

struct Broken<'held> {
    judged: &'held Judged,
    path: &'held str,
    mark: &'held Mark,
}

fn violation(found: Broken<'_>) -> Violation {
    let Broken { judged, path, mark } = found;
    let first = mark.text.lines().next().unwrap_or_default();
    let message = format!("line {}: `{first}` {}", mark.line, judged.fault);
    Finding { path, message }.under(judged.rule)
}
