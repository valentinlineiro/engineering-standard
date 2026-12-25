use super::{Line, Register, expired, fault, fields, has_passed, malformed, policy, report};
use super::{unassessed, written};
use crate::checks::domain::coverage::assess::{Ran, Window};
use crate::checks::domain::shared::{ReadError, Report, Violation};

const RULES: [&[&str]; 3] = [&["EXC-1"], &["EXC-2"], &["EXC-3"]];

type Asked<'held> = (Result<Vec<String>, ReadError>, Vec<Ran>, &'held Window);

/// Drops the excepted findings and adds what the lines themselves break.
pub fn applied(asked: Asked<'_>) -> Vec<Ran> {
    let (lines, ran, window) = asked;
    let lines = match lines {
        Ok(lines) => lines,
        Err(error) => {
            let unknown = RULES.map(|rules| unread((rules, &error)));
            return ran.into_iter().chain(unknown).collect();
        }
    };
    let register = register((lines, &ran));
    let (mut ran, unused) = excepted((&register, ran, window));
    let first = unassessed(&register).map_or_else(|| Ok(malformed(&register, window)), Err);
    let outcomes = [first, Ok(expired(&register, window)), Ok(unused)];
    let judged = RULES.into_iter().zip(outcomes);
    ran.extend(judged.map(|(rules, outcome)| Ran { rules, outcome }));
    ran
}

fn register(found: (Vec<String>, &[Ran])) -> Register {
    let (lines, ran) = found;
    let checked = ran.iter().flat_map(|ran| ran.rules.iter());
    let checked = checked.chain(RULES.into_iter().flatten()).copied();
    Register {
        checked: checked.collect(),
        lines,
    }
}

fn unread(asked: (&'static [&'static str], &ReadError)) -> Ran {
    let (rules, error) = asked;
    Ran {
        rules,
        outcome: Err(error.clone()),
    }
}

/// EXC-3: a line that is in force and finds nothing in a rule that ran. Gives
/// back the runs without the findings the lines except.
fn excepted(asked: (&Register, Vec<Ran>, &Window)) -> (Vec<Ran>, Report) {
    let (register, mut ran, window) = asked;
    let lines = written(register).filter_map(fields);
    let in_force = lines.filter(|line| {
        let sound = policy(line.rule).is_some() && fault((line, register, window)).is_none();
        sound && !has_passed((line, window))
    });
    let mut unused = Vec::new();
    for line in in_force {
        let finds_nothing = is_idle((&line, &ran));
        ran = ran.into_iter().map(|ran| without((&line, ran))).collect();
        if finds_nothing {
            unused.push((line.number, "excepts nothing".to_string()));
        }
    }
    (ran, report(("EXC-3", unused)))
}

/// Its rule ran and none of what it found is what the line names.
fn is_idle(asked: (&Line, &[Ran])) -> bool {
    let (line, ran) = asked;
    let judged = ran
        .iter()
        .any(|ran| ran.rules.contains(&line.rule) && ran.outcome.is_ok());
    let reports = ran.iter().filter_map(|ran| ran.outcome.as_ref().ok());
    let mut violations = reports.flat_map(|report| &report.violations);
    judged && !violations.any(|found| is_excepted((line, found)))
}

fn is_excepted(asked: (&Line, &Violation)) -> bool {
    let (line, violation) = asked;
    violation.rule == line.rule && violation.subject == line.subject
}

fn without(asked: (&Line, Ran)) -> Ran {
    let (line, ran) = asked;
    let outcome = ran.outcome.map(|report| {
        let found = report.violations.into_iter();
        let kept = found.filter(|violation| !is_excepted((line, violation)));
        Report {
            violations: kept.collect(),
        }
    });
    Ran {
        rules: ran.rules,
        outcome,
    }
}
