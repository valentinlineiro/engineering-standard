use super::{Line, Register, expired, fault, fields, has_passed, malformed, policy, report};
use super::{unassessed, written};
use crate::checks::domain::coverage::assess::{Ran, Window};
use crate::checks::domain::shared::{ReadError, Report};

const RULES: [&[&str]; 3] = [&["EXC-1"], &["EXC-2"], &["EXC-3"]];

type Asked<'a> = (Result<Vec<String>, ReadError>, Vec<Ran>, &'a Window);

/// Drops the excepted findings and adds what the lines themselves break.
pub fn applied(asked: Asked<'_>) -> Vec<Ran> {
    let (lines, mut ran, window) = asked;
    let lines = match lines {
        Ok(lines) => lines,
        Err(error) => {
            ran.extend(RULES.map(|rules| unread((rules, &error))));
            return ran;
        }
    };
    let checked = ran.iter().flat_map(|ran| ran.rules.iter());
    let checked = checked.chain(RULES.into_iter().flatten()).copied();
    let register = Register {
        checked: checked.collect(),
        lines,
    };
    let unused = excepted((&register, &mut ran, window));
    let first = unassessed(&register).map_or_else(|| Ok(malformed(&register, window)), Err);
    let outcomes = [first, Ok(expired(&register, window)), Ok(unused)];
    let judged = RULES.into_iter().zip(outcomes);
    ran.extend(judged.map(|(rules, outcome)| Ran { rules, outcome }));
    ran
}

fn unread(asked: (&'static [&'static str], &ReadError)) -> Ran {
    let (rules, error) = asked;
    Ran {
        rules,
        outcome: Err(error.clone()),
    }
}

/// EXC-3: a line that is in force and finds nothing in a rule that ran.
fn excepted(asked: (&Register, &mut Vec<Ran>, &Window)) -> Report {
    let (register, ran, window) = asked;
    let lines = written(register).filter_map(fields);
    let in_force = lines.filter(|line| {
        let sound = policy(line.rule).is_some() && fault((line, register, window)).is_none();
        sound && !has_passed((line, window))
    });
    let mut unused = Vec::new();
    for line in in_force {
        let judged = ran.iter().any(|ran| {
            let ran_it = ran.rules.contains(&line.rule);
            ran_it && ran.outcome.is_ok()
        });
        if judged && !dropped((&line, ran)) {
            unused.push((line.number, "excepts nothing".to_string()));
        }
    }
    report(("EXC-3", unused))
}

fn dropped(asked: (&Line, &mut Vec<Ran>)) -> bool {
    let (line, ran) = asked;
    let mut any = false;
    let reports = ran.iter_mut().filter_map(|ran| ran.outcome.as_mut().ok());
    for found in reports {
        let before = found.violations.len();
        found
            .violations
            .retain(|violation| violation.rule != line.rule || violation.subject != line.subject);
        any |= found.violations.len() < before;
    }
    any
}
