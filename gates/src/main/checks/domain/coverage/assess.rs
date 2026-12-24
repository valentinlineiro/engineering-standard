use super::pending::{self, listed};
use super::{Book, Rule};
use crate::checks::domain::shared::{ReadError, Report};

const ESCALATED: &str = "CTL-1";

pub struct Window {
    pub today: String,
    pub latest: String,
}

/// The outcome of one group of checks and the rules it covers.
pub struct Ran {
    pub rules: &'static [&'static str],
    pub outcome: Result<Report, ReadError>,
}

pub struct Evidence {
    pub phase: String,
    pub book: Book,
    pub ran: Vec<Ran>,
    pub window: Window,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Pass,
    Fail,
    Escalate,
    Pending,
    NotAssessed,
}

#[derive(Debug, PartialEq)]
pub struct Line {
    pub status: Status,
    pub rule: String,
    pub class: String,
    pub phase: String,
    pub detail: String,
}

pub fn assess(evidence: Evidence) -> Vec<Line> {
    let selected = selected(&evidence).into_iter();
    let mut lines: Vec<Line> = selected
        .flat_map(|rule| judged((&evidence, rule)))
        .collect();
    lines.extend(pending::faults(&evidence));
    lines
}

pub(super) fn line(found: (Status, &Rule, &str)) -> Line {
    let (status, rule, detail) = found;
    Line {
        status,
        rule: rule.id.clone(),
        class: rule.class.clone(),
        phase: rule.phase.clone(),
        detail: detail.to_string(),
    }
}

fn covers(asked: (&str, &Rule)) -> bool {
    let (phase, rule) = asked;
    rule.phase == phase || (phase == "pr" && rule.phase == "hook")
}

/// Rules of the phase on the change or on its base, plus, in any phase,
/// those the change deleted or left with neither check nor entry.
fn selected(evidence: &Evidence) -> Vec<&Rule> {
    let book = &evidence.book;
    let covered = |rule: &Rule| covers((&evidence.phase, rule));
    let kept = book.rules.iter().filter(|rule| {
        let mut before = book.base_rules.iter();
        covered(rule)
            || before.any(|old| old.id == rule.id && covered(old))
            || is_uncovered_by_change((evidence, rule))
    });
    let deleted = book.base_rules.iter().filter(|old| is_gone((book, old)));
    kept.chain(deleted).collect()
}

/// New, or without the entry it had, and nothing checks it.
fn is_uncovered_by_change(asked: (&Evidence, &Rule)) -> bool {
    let (evidence, rule) = asked;
    let book = &evidence.book;
    let id = rule.id.as_str();
    let checked = evidence.ran.iter().any(|ran| ran.rules.contains(&id));
    let is_new = !book.base_rules.iter().any(|old| old.id == id);
    let had_entry = book.base_pending.as_deref();
    let had_entry = had_entry.is_some_and(|entries| listed((entries, id)).is_some());
    let compared = !book.base_rules.is_empty();
    let unlisted = listed((&book.pending, id)).is_none();
    compared && unlisted && !checked && (is_new || had_entry)
}

fn is_gone(asked: (&Book, &Rule)) -> bool {
    let (book, old) = asked;
    !book.rules.iter().any(|rule| rule.id == old.id)
}

fn judged(asked: (&Evidence, &Rule)) -> Vec<Line> {
    let (evidence, rule) = asked;
    if is_gone((&evidence.book, rule)) {
        return vec![line((Status::Escalate, rule, "removed by this change"))];
    }
    let mut ran = evidence.ran.iter();
    match ran.find(|ran| ran.rules.contains(&rule.id.as_str())) {
        Some(ran) => checked((ran, rule)),
        None => vec![unchecked((evidence, rule))],
    }
}

fn checked(asked: (&Ran, &Rule)) -> Vec<Line> {
    let (ran, rule) = asked;
    let report = match &ran.outcome {
        Ok(report) => report,
        Err(error) => return vec![line((Status::NotAssessed, rule, &error.message))],
    };
    let broken = report
        .violations
        .iter()
        .filter(|found| found.rule == rule.id);
    let found: Vec<String> = broken
        .map(|found| format!("{}: {}", found.path, found.message))
        .collect();
    reported((rule, found))
}

/// A failure is listed finding by finding; an escalation names one and counts the rest.
fn reported(asked: (&Rule, Vec<String>)) -> Vec<Line> {
    let (rule, found) = asked;
    let Some(first) = found.first() else {
        return vec![line((Status::Pass, rule, ""))];
    };
    if rule.id != ESCALATED {
        let failed = found.iter();
        return failed
            .map(|detail| line((Status::Fail, rule, detail)))
            .collect();
    }
    let more = match found.len() - 1 {
        0 => String::new(),
        others => format!(" (and {others} more)"),
    };
    vec![line((Status::Escalate, rule, &format!("{first}{more}")))]
}

fn unchecked(asked: (&Evidence, &Rule)) -> Line {
    let (evidence, rule) = asked;
    match listed((&evidence.book.pending, &rule.id)) {
        None => line((Status::NotAssessed, rule, "no check")),
        Some(entry) if entry.until < evidence.window.today => {
            line((Status::Fail, rule, "pending date passed"))
        }
        Some(entry) => line((Status::Pending, rule, &format!("until {}", entry.until))),
    }
}
