use super::error_mapper;
use super::mapper::{FAIL, NOT_ASSESSED, Outcome, PASS};
use super::time_mapper;
use crate::checks::application::rulebook::Asked;
use crate::checks::application::run_phase::Assessed;
use crate::checks::domain::coverage::PHASES;
use crate::checks::domain::coverage::assess::{Line, Status};
use crate::checks::domain::shared::{ReadError, written_number};
use std::collections::HashSet;

const COUNTED: [Status; 5] = [
    Status::Pass,
    Status::Fail,
    Status::Escalate,
    Status::Pending,
    Status::NotAssessed,
];

/// `run --phase <phase> [--base <rev> [--triggered <seconds>]]`.
pub fn asked(words: &[&str]) -> Option<Asked> {
    let ["run", "--phase", phase, rest @ ..] = words else {
        return None;
    };
    let (base, triggered) = match rest {
        [] => (None, None),
        ["--base", base] => (Some(base), None),
        ["--base", base, "--triggered", at] => (Some(base), Some(written_number(at)?)),
        _ => return None,
    };
    PHASES.contains(phase).then(|| Asked {
        phase: phase.to_string(),
        base: base.map(|base| base.to_string()),
        triggered,
    })
}

pub fn printed(run: Result<Assessed, ReadError>) -> Outcome {
    match run {
        Ok(found) => listed(found),
        Err(error) => error_mapper::unassessed(error),
    }
}

fn listed(assessed: Assessed) -> Outcome {
    let found = &assessed.lines;
    let mut lines: Vec<String> = found.iter().map(written).collect();
    lines.extend(time_mapper::written(&assessed.times));
    lines.push(summary(found));
    Outcome {
        status: exit(found),
        lines,
    }
}

fn exit(found: &[Line]) -> u8 {
    let any = |status| found.iter().any(|line| line.status == status);
    if any(Status::Fail) {
        return FAIL;
    }
    if any(Status::NotAssessed) {
        return NOT_ASSESSED;
    }
    PASS
}

fn written(line: &Line) -> String {
    let status = word(line.status);
    let text = format!(
        "{status} {} {} {} {}",
        line.rule.id, line.rule.class, line.rule.phase, line.detail
    );
    text.trim_end().to_string()
}

fn summary(found: &[Line]) -> String {
    let counts = COUNTED.map(|status| {
        let of_status = found.iter().filter(|line| line.status == status);
        let rules: HashSet<&str> = of_status.map(|line| line.rule.id.as_str()).collect();
        format!("{} {}", rules.len(), word(status))
    });
    counts.join(", ")
}

fn word(status: Status) -> &'static str {
    match status {
        Status::Pass => "pass",
        Status::Fail => "fail",
        Status::Escalate => "escalate",
        Status::Pending => "pending",
        Status::NotAssessed => "not-assessed",
    }
}
