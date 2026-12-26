use super::{
    Aged, Faults, Line, Register, Review, Stated, expired, fault, fields, has_passed, malformed,
};
use super::{policy, report};
use super::{unassessed, written};
use crate::checks::domain::coverage::assess::{Ran, Window};
use crate::checks::domain::shared::{ReadError, Report, Violation};

const RULES: [&[&str]; 3] = [&["EXC-1"], &["EXC-2"], &["EXC-3"]];

/// The lines of the file, what the checks found and the dates that count.
pub struct Applying<'held> {
    pub lines: Result<Vec<String>, ReadError>,
    pub ran: Vec<Ran>,
    pub window: &'held Window,
}

/// Drops the excepted findings and adds what the lines themselves break.
pub fn applied(asked: Applying<'_>) -> Vec<Ran> {
    let Applying { lines, ran, window } = asked;
    let lines = match lines {
        Ok(lines) => lines,
        Err(error) => {
            let error = &error;
            let unknown = RULES.map(|rules| unread(Unread { rules, error }));
            return ran.into_iter().chain(unknown).collect();
        }
    };
    let register = &register(Written { lines, ran: &ran });
    under_register(Excepting {
        register,
        ran,
        window,
    })
}

/// Drops what the lines except and adds what they break.
fn under_register(asked: Excepting<'_>) -> Vec<Ran> {
    let (register, window) = (asked.register, asked.window);
    let (mut ran, unused) = excepted(asked);
    ran.extend(of_the_lines(Lines {
        register,
        window,
        unused,
    }));
    ran
}

struct Lines<'held> {
    register: &'held Register,
    window: &'held Window,
    unused: Report,
}

/// What the lines themselves break, one run for each exception rule.
fn of_the_lines(asked: Lines<'_>) -> impl Iterator<Item = Ran> {
    let Lines {
        register,
        window,
        unused,
    } = asked;
    let review = || Review { register, window };
    let first = unassessed(register).map_or_else(|| Ok(malformed(review())), Err);
    let outcomes = [first, Ok(expired(review())), Ok(unused)];
    let judged = RULES.into_iter().zip(outcomes);
    judged.map(|(rules, outcome)| Ran { rules, outcome })
}

struct Written<'held> {
    lines: Vec<String>,
    ran: &'held [Ran],
}

fn register(found: Written<'_>) -> Register {
    let Written { lines, ran } = found;
    let checked = ran.iter().flat_map(|ran| ran.rules.iter());
    let checked = checked.chain(RULES.into_iter().flatten()).copied();
    Register {
        checked: checked.collect(),
        lines,
    }
}

struct Unread<'held> {
    rules: &'static [&'static str],
    error: &'held ReadError,
}

fn unread(asked: Unread<'_>) -> Ran {
    let Unread { rules, error } = asked;
    Ran {
        rules,
        outcome: Err(error.clone()),
    }
}

struct Excepting<'held> {
    register: &'held Register,
    ran: Vec<Ran>,
    window: &'held Window,
}

/// EXC-3: a line that is in force and finds nothing in a rule that ran. Gives
/// back the runs without the findings the lines except.
fn excepted(asked: Excepting<'_>) -> (Vec<Ran>, Report) {
    let Excepting {
        register,
        mut ran,
        window,
    } = asked;
    let mut unused = Vec::new();
    for line in &in_force(Dates { register, window }) {
        let finds_nothing = is_idle(Claim { line, ran: &ran });
        let runs = ran.into_iter();
        ran = runs.map(|ran| without(Removal { line, ran })).collect();
        unused.extend(finds_nothing.then(|| (line.number, "excepts nothing".to_string())));
    }
    let (rule, lines) = ("EXC-3", unused);
    (ran, report(Faults { rule, lines }))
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
    let reports = ran.iter().filter_map(|ran| ran.outcome.as_ref().ok());
    let mut violations = reports.flat_map(|report| &report.violations);
    judged
        && !violations.any(|found| {
            is_excepted(Matching {
                line,
                violation: found,
            })
        })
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
