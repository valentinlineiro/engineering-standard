use super::{Aged, Faults, Line, Register, Stated, expired, fault, fields, has_passed, malformed};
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
            let unknown = RULES.map(|rules| {
                unread(Unread {
                    rules,
                    error: &error,
                })
            });
            return ran.into_iter().chain(unknown).collect();
        }
    };
    let register = register(Written { lines, ran: &ran });
    let (mut ran, unused) = excepted(Excepting {
        register: &register,
        ran,
        window,
    });
    let first = unassessed(&register).map_or_else(|| Ok(malformed(&register, window)), Err);
    let outcomes = [first, Ok(expired(&register, window)), Ok(unused)];
    let judged = RULES.into_iter().zip(outcomes);
    ran.extend(judged.map(|(rules, outcome)| Ran { rules, outcome }));
    ran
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
    let lines = written(register).filter_map(fields);
    let in_force = lines.filter(|line| {
        let sound = policy(line.rule).is_some()
            && fault(Stated {
                line,
                register,
                window,
            })
            .is_none();
        sound && !has_passed(Aged { line, window })
    });
    let mut unused = Vec::new();
    for line in in_force {
        let finds_nothing = is_idle(Claim {
            line: &line,
            ran: &ran,
        });
        ran = ran
            .into_iter()
            .map(|ran| without(Removal { line: &line, ran }))
            .collect();
        if finds_nothing {
            unused.push((line.number, "excepts nothing".to_string()));
        }
    }
    (
        ran,
        report(Faults {
            rule: "EXC-3",
            lines: unused,
        }),
    )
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
