//! What the evidence says of one rule.

use super::Rule;
use super::assess::{Dropped, Evidence, Line, Ran, Status, Verdict, is_gone, line};
use super::pending::{Sought, listed};

const ESCALATED: &str = "CTL-1";

pub(super) struct Judged<'held> {
    pub(super) evidence: &'held Evidence,
    pub(super) rule: &'held Rule,
}

pub(super) fn judged(asked: Judged<'_>) -> Vec<Line> {
    let Judged { evidence, rule } = asked;
    if is_gone(Dropped {
        book: &evidence.book,
        old: rule,
    }) {
        return vec![line(Verdict {
            status: Status::Escalate,
            rule,
            detail: "removed by this change",
        })];
    }
    let mut ran = evidence.ran.iter();
    match ran.find(|ran| ran.rules.contains(&rule.id.as_str())) {
        Some(ran) => checked(Covered { ran, rule }),
        None => vec![unchecked(Judged { evidence, rule })],
    }
}

struct Covered<'held> {
    ran: &'held Ran,
    rule: &'held Rule,
}

fn checked(asked: Covered<'_>) -> Vec<Line> {
    let Covered { ran, rule } = asked;
    let report = match &ran.outcome {
        Ok(report) => report,
        Err(error) => {
            return vec![line(Verdict {
                status: Status::NotAssessed,
                rule,
                detail: &error.message,
            })];
        }
    };
    let broken = report
        .violations
        .iter()
        .filter(|found| found.rule == rule.id);
    let found: Vec<String> = broken
        .map(|found| format!("{}: {}", found.path, found.message))
        .collect();
    reported(Reported { rule, found })
}

struct Reported<'held> {
    rule: &'held Rule,
    found: Vec<String>,
}

/// A failure is listed finding by finding; an escalation names one and counts the rest.
fn reported(asked: Reported<'_>) -> Vec<Line> {
    let Reported { rule, found } = asked;
    let Some(first) = found.first() else {
        return vec![line(Verdict {
            status: Status::Pass,
            rule,
            detail: "",
        })];
    };
    if rule.id != ESCALATED {
        let failed = found.iter();
        return failed
            .map(|detail| {
                line(Verdict {
                    status: Status::Fail,
                    rule,
                    detail,
                })
            })
            .collect();
    }
    let more = match found.len() - 1 {
        0 => String::new(),
        others => format!(" (and {others} more)"),
    };
    vec![line(Verdict {
        status: Status::Escalate,
        rule,
        detail: &format!("{first}{more}"),
    })]
}

fn unchecked(asked: Judged<'_>) -> Line {
    let Judged { evidence, rule } = asked;
    match listed(Sought {
        entries: &evidence.book.pending,
        id: &rule.id,
    }) {
        None => line(Verdict {
            status: Status::NotAssessed,
            rule,
            detail: "no check",
        }),
        Some(entry) if entry.until < evidence.window.today => line(Verdict {
            status: Status::Fail,
            rule,
            detail: "pending date passed",
        }),
        Some(entry) => line(Verdict {
            status: Status::Pending,
            rule,
            detail: &format!("until {}", entry.until),
        }),
    }
}
