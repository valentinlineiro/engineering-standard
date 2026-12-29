//! What the evidence says of one rule.

use super::Rule;
use super::assess::{Dropped, Evidence, Line, Ran, Status, Verdict, is_gone, line};
use super::pending::{Sought, listed};
use crate::checks::domain::shared::Report;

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
    match &asked.ran.outcome {
        Ok(report) => broken(Broken {
            report,
            rule: asked.rule,
        }),
        Err(error) => vec![line(Verdict {
            status: Status::NotAssessed,
            rule: asked.rule,
            detail: &error.message,
        })],
    }
}

struct Broken<'held> {
    report: &'held Report,
    rule: &'held Rule,
}

fn broken(asked: Broken<'_>) -> Vec<Line> {
    let Broken { report, rule } = asked;
    let violations = report.violations.iter();
    let broken = violations.filter(|found| found.rule == rule.id);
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
    let rule = asked.rule;
    let standings = standings(asked).into_iter();
    standings
        .map(|standing| {
            line(Verdict {
                status: standing.status,
                rule,
                detail: &standing.detail,
            })
        })
        .collect()
}

/// How a rule stands and why.
struct Standing {
    status: Status,
    detail: String,
}

fn standings(asked: Reported<'_>) -> Vec<Standing> {
    let Reported { rule, found } = asked;
    let stands = |status| move |detail| Standing { status, detail };
    let Some(first) = found.first() else {
        return vec![stands(Status::Pass)(String::new())];
    };
    if rule.id != ESCALATED {
        return found.into_iter().map(stands(Status::Fail)).collect();
    }
    let more = match found.len() - 1 {
        0 => String::new(),
        others => format!(" (and {others} more)"),
    };
    vec![stands(Status::Escalate)(format!("{first}{more}"))]
}

fn unchecked(asked: Judged<'_>) -> Line {
    let rule = asked.rule;
    let Standing { status, detail } = unlisted(asked);
    line(Verdict {
        status,
        rule,
        detail: &detail,
    })
}

/// A rule without a check stands by its entry in the pending list.
fn unlisted(asked: Judged<'_>) -> Standing {
    let Judged { evidence, rule } = asked;
    let (entries, id) = (&evidence.book.pending, &rule.id);
    let stands = |status| move |detail| Standing { status, detail };
    match listed(Sought { entries, id }) {
        None => stands(Status::NotAssessed)("no check".to_string()),
        Some(entry) if entry.until < evidence.window.today => {
            stands(Status::Fail)("pending date passed".to_string())
        }
        Some(entry) => stands(Status::Pending)(format!("until {}", entry.until)),
    }
}
