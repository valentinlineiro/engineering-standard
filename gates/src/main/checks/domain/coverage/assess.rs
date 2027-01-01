use super::pending::{self, Sought, listed};
use super::verdict::{Judged, judged};
use super::{Book, Rule};
use crate::checks::domain::shared::{ReadError, Report};
use std::collections::BTreeSet;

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
    pub rule: Rule,
    pub detail: String,
}

pub fn assess(evidence: Evidence) -> Vec<Line> {
    let selected = selected(&evidence).into_iter();
    let mut lines: Vec<Line> = selected
        .flat_map(|rule| {
            judged(Judged {
                evidence: &evidence,
                rule,
            })
        })
        .collect();
    lines.extend(pending::faults(&evidence));
    lines
}

pub(super) struct Verdict<'held> {
    pub(super) status: Status,
    pub(super) rule: &'held Rule,
    pub(super) detail: &'held str,
}

pub(super) fn line(found: Verdict<'_>) -> Line {
    let Verdict {
        status,
        rule,
        detail,
    } = found;
    Line {
        status,
        rule: rule.clone(),
        detail: detail.to_string(),
    }
}

struct Covering<'held> {
    phase: &'held str,
    rule: &'held Rule,
}

fn covers(asked: Covering<'_>) -> bool {
    let Covering { phase, rule } = asked;
    rule.phase == phase || (phase == "pr" && rule.phase == "hook")
}

/// The rules of the groups read that found nothing of them.
pub fn passing(ran: &[Ran]) -> BTreeSet<&'static str> {
    let read = ran.iter().flat_map(|ran| {
        let reports = ran.outcome.iter();
        reports.flat_map(|report| {
            let broken = |id: &&str| report.violations.iter().any(|found| found.rule == *id);
            ran.rules.iter().copied().filter(move |id| !broken(id))
        })
    });
    read.collect()
}

/// A rule looked for in a phase.
pub struct Phased<'held> {
    pub phase: &'held str,
    pub id: &'held str,
}

impl Book {
    /// Whether the phase judges the rule.
    pub fn asks(&self, asked: Phased<'_>) -> bool {
        let Phased { phase, id } = asked;
        let mut rules = self.rules.iter().filter(|rule| rule.id == id);
        rules.any(|rule| covers(Covering { phase, rule }))
    }
}

/// Rules of the phase on the change or on its base, plus, in any phase,
/// those the change deleted or left with neither check nor entry.
fn selected(evidence: &Evidence) -> Vec<&Rule> {
    let book = &evidence.book;
    let covered = |rule: &Rule| {
        covers(Covering {
            phase: &evidence.phase,
            rule,
        })
    };
    let kept = book.rules.iter().filter(|rule| {
        let mut before = book.base_rules.iter();
        covered(rule)
            || before.any(|old| old.id == rule.id && covered(old))
            || is_uncovered_by_change(Judged { evidence, rule })
    });
    let deleted = book
        .base_rules
        .iter()
        .filter(|old| is_gone(Dropped { book, old }));
    kept.chain(deleted).collect()
}

/// New, or without the entry it had, and nothing checks it.
fn is_uncovered_by_change(asked: Judged<'_>) -> bool {
    let Judged { evidence, rule } = asked;
    let book = &evidence.book;
    let id = rule.id.as_str();
    let checked = evidence.ran.iter().any(|ran| ran.rules.contains(&id));
    let is_new = !book.base_rules.iter().any(|old| old.id == id);
    let had_entry = book.base_pending.as_deref();
    let had_entry = had_entry.is_some_and(|entries| listed(Sought { entries, id }).is_some());
    let compared = !book.base_rules.is_empty();
    let unlisted = listed(Sought {
        entries: &book.pending,
        id,
    })
    .is_none();
    compared && unlisted && !checked && (is_new || had_entry)
}

pub(super) struct Dropped<'held> {
    pub(super) book: &'held Book,
    pub(super) old: &'held Rule,
}

pub(super) fn is_gone(asked: Dropped<'_>) -> bool {
    let Dropped { book, old } = asked;
    !book.rules.iter().any(|rule| rule.id == old.id)
}
