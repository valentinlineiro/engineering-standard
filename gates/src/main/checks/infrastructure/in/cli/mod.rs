pub mod assessment_mapper;
pub mod error_mapper;
pub mod mapper;
mod time_mapper;

use self::error_mapper::Answered;
use crate::checks::application::check_change::CheckChange;
use crate::checks::application::check_control::CheckControl;
use crate::checks::application::check_documentation::CheckDocumentation;
use crate::checks::application::run_phase::RunPhase;
use crate::checks::domain::shared::ReadError;
use std::io::Write;
use std::process::ExitCode;

pub struct Checks {
    pub documentation: CheckDocumentation,
    pub change: CheckChange,
    pub control: CheckControl,
    pub phase: RunPhase,
}

pub fn serve(checks: Result<Checks, ReadError>) -> ExitCode {
    match checks {
        Ok(checks) => served(checks),
        Err(fault) => answer(error_mapper::unassessed(fault)),
    }
}

fn served(checks: Checks) -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let words: Vec<_> = arguments
        .iter()
        .map(|word| word.to_string_lossy())
        .collect();
    let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    match words.as_slice() {
        ["docs"] => answer(mapper::outcome(checks.documentation.run())),
        other => answer(dispatched(Command {
            checks: &checks,
            words: other,
        })),
    }
}

struct Command<'held> {
    checks: &'held Checks,
    words: &'held [&'held str],
}

fn dispatched(asked: Command<'_>) -> mapper::Outcome {
    let Command { checks, words } = asked;
    match assessment_mapper::asked(words) {
        Some(run) => assessment_mapper::printed(checks.phase.run(&run)),
        None => compared(asked),
    }
}

fn compared(asked: Command<'_>) -> mapper::Outcome {
    let Command { checks, words } = asked;
    match words {
        ["change", "--base", base] => changed(Based { checks, base }),
        ["control", "--base", base] => controlled(Based { checks, base }),
        other => mapper::usage(other),
    }
}

struct Based<'held> {
    checks: &'held Checks,
    base: &'held str,
}

fn changed(asked: Based<'_>) -> mapper::Outcome {
    mapper::outcome(asked.checks.change.run(asked.base))
}

fn controlled(asked: Based<'_>) -> mapper::Outcome {
    mapper::outcome(asked.checks.control.run(asked.base))
}

fn answer(outcome: mapper::Outcome) -> ExitCode {
    let text = outcome.lines.join("\n");
    let written = writeln!(std::io::stdout(), "{text}");
    ExitCode::from(error_mapper::answered(Answered {
        written,
        status: outcome.status,
    }))
}
