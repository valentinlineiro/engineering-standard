//! EXC-3, and the findings the lines in force drop.

use super::{Aged, Faults, Line, Register, Stated, fault, fields, has_passed};
use super::{policy, report, written};
use crate::checks::domain::coverage::assess::{Ran, Window};
use crate::checks::domain::shared::{ReadError, Report, Violation};

pub(super) struct Excepting<'held> {
    pub(super) register: &'held Register,
    pub(super) ran: Vec<Ran>,
    pub(super) window: &'held Window,
}

/// EXC-3: a line that is in force and finds nothing in a rule that ran. Gives
/// back the runs without the findings the lines except.
pub(super) fn excepted(asked: Excepting<'_>) -> (Vec<Ran>, Result<Report, ReadError>) {
    let Excepting {
        register,
        mut ran,
        window,
    } = asked;
    let mut unused = Vec::new();
    let mut lines = in_force(Dates { register, window });
    lines.retain(|line| !is_settled(Settled { line, register }));
    for line in &lines {
        let claim = Claim { line, ran: &ran };
        let finds_nothing = is_idle(claim);
        let runs = ran.into_iter();
        ran = runs.map(|ran| without(Removal { line, ran })).collect();
        unused.extend(finds_nothing.then(|| (line.number, "excepts nothing".to_string())));
    }
    let (rule, lines) = ("EXC-3", unused);
    let unused = report(Faults { rule, lines });
    (ran, dated_by_the_base(register).map(|()| unused))
}

struct Dates<'held> {
    register: &'held Register,
    window: &'held Window,
}

/// The lines written as their rule asks and not past their date.
fn in_force(asked: Dates<'_>) -> Vec<Line<'_>> {
    let Dates { register, window } = asked;
    let lines = written(register).filter_map(fields);
    let kept = lines.filter(|line| {
        is_in_force(Stated {
            line,
            register,
            window,
        })
    });
    kept.collect()
}

/// Written as its rule asks and not past its date.
fn is_in_force(asked: Stated<'_>) -> bool {
    let Stated { line, window, .. } = asked;
    let sound = policy(line.rule).is_some() && fault(asked).is_none();
    sound && !has_passed(Aged { line, window })
}

struct Claim<'held> {
    line: &'held Line<'held>,
    ran: &'held [Ran],
}

/// Its rule ran and none of what it found is what the line names.
fn is_idle(asked: Claim<'_>) -> bool {
    let Claim { line, ran } = asked;
    let judged = ran
        .iter()
        .any(|ran| ran.rules.contains(&line.rule) && ran.outcome.is_ok());
    let reports = ran.iter().flat_map(|ran| ran.outcome.iter());
    let mut violations = reports.flat_map(|report| &report.violations);
    judged
        && !violations.any(|found| {
            is_excepted(Matching {
                line,
                violation: found,
            })
        })
}

struct Settled<'held> {
    line: &'held Line<'held>,
    register: &'held Register,
}

/// A line of a rule on one change counts only where it is added or edited: left
/// to except later changes, it would let them rewrite what it named.
fn is_settled(asked: Settled<'_>) -> bool {
    let Settled { line, register } = asked;
    let text = register.lines.get(line.number - 1);
    let held = text.is_some_and(|text| register.standing.iter().any(|held| held.contains(text)));
    held && judges_one_change(line)
}

fn judges_one_change(line: &Line<'_>) -> bool {
    policy(line.rule).is_some_and(|policy| policy.judges_one_change())
}

/// Without the lines of the base, whether a line of a rule on one change is
/// new cannot be told; no other line asks.
fn dated_by_the_base(register: &Register) -> Result<(), ReadError> {
    let mut lines = written(register).filter_map(fields);
    if lines.any(|line| judges_one_change(&line)) {
        read_base(register)
    } else {
        Ok(())
    }
}

fn read_base(register: &Register) -> Result<(), ReadError> {
    register.standing.as_ref().map(drop).map_err(Clone::clone)
}

struct Matching<'held> {
    line: &'held Line<'held>,
    violation: &'held Violation,
}

fn is_excepted(asked: Matching<'_>) -> bool {
    let Matching { line, violation } = asked;
    violation.rule == line.rule && violation.subject == line.subject
}

struct Removal<'held> {
    line: &'held Line<'held>,
    ran: Ran,
}

fn without(asked: Removal<'_>) -> Ran {
    let Removal { line, ran } = asked;
    let outcome = ran.outcome.map(|report| {
        let found = report.violations.into_iter();
        let kept = found.filter(|violation| !is_excepted(Matching { line, violation }));
        Report {
            violations: kept.collect(),
        }
    });
    Ran {
        rules: ran.rules,
        outcome,
    }
}
