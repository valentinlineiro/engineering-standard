mod apply;
mod policy;
mod unread;
mod unused;

pub use apply::{Applying, applied};
pub use policy::{Policy, policy};

use crate::checks::domain::coverage::assess::Window;
use crate::checks::domain::shared::{Finding, ReadError, Report, is_date};

const FILE: &str = "exceptions";
const NO_DATE: &str = "-";

/// The lines of `exceptions` and the rules that have a check.
pub struct Register {
    pub lines: Vec<String>,
    pub checked: Vec<&'static str>,
    /// The lines the base of the change already held.
    pub standing: Result<Vec<String>, ReadError>,
}

pub struct Line<'held> {
    pub number: usize,
    pub rule: &'held str,
    pub subject: &'held str,
    pub waiver: Waiver<'held>,
}

/// Until when the exception holds, and why it was given.
pub struct Waiver<'held> {
    pub date: &'held str,
    pub reason: &'held str,
}

/// A register judged under a window of dates.
pub struct Review<'held> {
    pub register: &'held Register,
    pub window: &'held Window,
}

/// A line of the file and its number.
struct Text<'held> {
    number: usize,
    line: &'held str,
}

/// EXC-1: the lines that are not written as a line must be.
pub fn malformed(review: Review<'_>) -> Report {
    let Review { register, window } = review;
    let found = written(register).filter_map(|text| {
        let number = text.number;
        let fault = match fields(text) {
            None => Some("not four fields".to_string()),
            Some(line) => fault(Stated {
                line: &line,
                register,
                window,
            }),
        };
        fault.map(|what| (number, what))
    });
    report(Faults {
        rule: "EXC-1",
        lines: found.collect(),
    })
}

/// EXC-2: the lines whose date has passed.
pub fn expired(review: Review<'_>) -> Report {
    let Review { register, window } = review;
    let lines = written(register).filter_map(fields);
    let past = lines.filter(|line| has_passed(Aged { line, window }));
    let found = past.map(|line| (line.number, format!("{} has passed", line.waiver.date)));
    report(Faults {
        rule: "EXC-2",
        lines: found.collect(),
    })
}

/// Whether a rule without a check accepts a line cannot be told.
pub fn unassessed(register: &Register) -> Option<ReadError> {
    let mut lines = written(register).filter_map(fields);
    let unknown = lines.find(|line| !register.checked.contains(&line.rule))?;
    let message = format!("line {}: {} has no check yet", unknown.number, unknown.rule);
    Some(ReadError { message })
}

fn written(register: &Register) -> impl Iterator<Item = Text<'_>> {
    let lines = register.lines.iter().enumerate();
    let numbered = lines.map(|(index, line)| Text {
        number: index + 1,
        line: line.trim_end_matches('\r'),
    });
    numbered.filter(|text| !text.line.is_empty())
}

fn fields(text: Text<'_>) -> Option<Line<'_>> {
    let Text { number, line } = text;
    let parts: Vec<&str> = line.split('\t').collect();
    let [rule, subject, date, reason] = parts[..] else {
        return None;
    };
    Some(Line {
        number,
        rule,
        subject,
        waiver: Waiver { date, reason },
    })
}

struct Stated<'held> {
    line: &'held Line<'held>,
    register: &'held Register,
    window: &'held Window,
}

fn fault(asked: Stated<'_>) -> Option<String> {
    let Stated {
        line,
        register,
        window,
    } = asked;
    if line.waiver.reason.trim().is_empty() {
        return Some("no reason".to_string());
    }
    let Some(policy) = policy(line.rule) else {
        let known = register.checked.contains(&line.rule);
        return known.then(|| format!("{} accepts no exception", line.rule));
    };
    dated(Dated {
        line,
        policy: &policy,
        window,
    })
}

struct Dated<'held> {
    line: &'held Line<'held>,
    policy: &'held Policy,
    window: &'held Window,
}

fn dated(asked: Dated<'_>) -> Option<String> {
    let Dated {
        line,
        policy,
        window,
    } = asked;
    let dated = line.waiver.date != NO_DATE;
    if dated && !is_date(line.waiver.date) {
        Some("the date is not YYYY-MM-DD or -".to_string())
    } else if dated && line.waiver.date > window.latest.as_str() {
        Some("more than 180 days ahead".to_string())
    } else if dated && policy.takes_no_date() {
        Some(format!("{} takes no date", line.rule))
    } else {
        let written = policy.is_subject(line.subject);
        (!written).then(|| "the subject is not written as its rule states".to_string())
    }
}

struct Aged<'held> {
    line: &'held Line<'held>,
    window: &'held Window,
}

fn has_passed(asked: Aged<'_>) -> bool {
    let Aged { line, window } = asked;
    is_date(line.waiver.date) && line.waiver.date < window.today.as_str()
}

struct Faults {
    rule: &'static str,
    lines: Vec<(usize, String)>,
}

fn report(found: Faults) -> Report {
    let Faults { rule, lines } = found;
    let violations = lines.into_iter().map(|(number, what)| {
        let message = format!("line {number}: {what}");
        Finding {
            path: FILE,
            message,
        }
        .under(rule)
    });
    Report {
        violations: violations.collect(),
    }
}
