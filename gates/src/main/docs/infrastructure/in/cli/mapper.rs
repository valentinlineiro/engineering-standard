use crate::docs::domain::snapshot::{ReadError, Report, Violation};

pub const PASS: u8 = 0;
pub const FAIL: u8 = 1;
pub const NOT_ASSESSED: u8 = 2;

const USAGE: &str = "usage: gate docs\n\nChecks the documentation rules of the current git repository.\nExit status: 0 pass, 1 fail, 2 not assessed.";

#[derive(Debug, PartialEq)]
pub struct Outcome {
    pub status: u8,
    pub lines: Vec<String>,
}

pub fn outcome(run: Result<Report, ReadError>) -> Outcome {
    match run {
        Ok(report) => reported(report),
        Err(error) => Outcome {
            status: NOT_ASSESSED,
            lines: vec![format!("{}: {}", error.code(), error.message)],
        },
    }
}

pub fn usage(status: u8) -> Outcome {
    let lines = vec![USAGE.to_string()];
    Outcome { status, lines }
}

fn reported(report: Report) -> Outcome {
    let failed = report.violations.iter().map(|found| line(("fail", found)));
    let unknown = report
        .unassessed
        .iter()
        .map(|found| line(("not-assessed", found)));
    let lines = failed.chain(unknown).collect();
    let clean = if report.unassessed.is_empty() {
        PASS
    } else {
        NOT_ASSESSED
    };
    let status = if report.violations.is_empty() {
        clean
    } else {
        FAIL
    };
    Outcome { status, lines }
}

fn line(entry: (&str, &Violation)) -> String {
    let (verdict, found) = entry;
    format!("{verdict} {} {}: {}", found.rule, found.path, found.message)
}
