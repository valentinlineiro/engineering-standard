use crate::checks::domain::shared::{ReadError, Report, Violation};

pub const PASS: u8 = 0;
pub const FAIL: u8 = 1;
pub const NOT_ASSESSED: u8 = 2;

const USAGE: &str = "usage: gate docs | gate change --base <rev> | gate control --base <rev> | gate run --phase <phase> [--base <rev> [--triggered <seconds>]]\n\ndocs: DOC-1, 2, 3, 7, 9 and SEC-8. change: DOC-5, DOC-8 and WF-1. control: CTL-1, fails when a control path changed.\nrun: every rule of hook, pr, rc, release, ship or nightly; pr includes hook.\n--triggered: when the run was triggered, in seconds since the epoch; without it COST-8 is not assessed.\nExit status: 0 pass, 1 fail, 2 not assessed.";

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

pub fn usage(words: &[&str]) -> Outcome {
    let status = if words == ["--help"] {
        PASS
    } else {
        NOT_ASSESSED
    };
    let lines = vec![USAGE.to_string()];
    Outcome { status, lines }
}

fn reported(report: Report) -> Outcome {
    let lines = report.violations.iter().map(line).collect();
    let status = if report.violations.is_empty() {
        PASS
    } else {
        FAIL
    };
    Outcome { status, lines }
}

fn line(found: &Violation) -> String {
    format!("fail {} {}: {}", found.rule, found.path, found.message)
}
