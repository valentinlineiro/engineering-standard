pub mod assessment;
pub mod mapper;

use crate::checks::application::check_change::CheckChange;
use crate::checks::application::check_control::CheckControl;
use crate::checks::application::check_documentation::CheckDocumentation;
use crate::checks::application::run_phase::RunPhase;
use std::io::Write;
use std::process::ExitCode;

pub struct Checks {
    pub documentation: CheckDocumentation,
    pub change: CheckChange,
    pub control: CheckControl,
    pub phase: RunPhase,
}

pub fn serve(checks: Checks) -> ExitCode {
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
    match assessment::asked(words) {
        Some(run) => assessment::printed(checks.phase.run(&run)),
        None => compared(asked),
    }
}

fn compared(asked: Command<'_>) -> mapper::Outcome {
    let Command { checks, words } = asked;
    match words {
        ["change", "--base", base] => mapper::outcome(checks.change.run(base)),
        ["control", "--base", base] => mapper::outcome(checks.control.run(base)),
        other => mapper::usage(other),
    }
}

fn answer(outcome: mapper::Outcome) -> ExitCode {
    let text = outcome.lines.join("\n");
    let written = writeln!(std::io::stdout(), "{text}");
    ExitCode::from(written.map_or(mapper::NOT_ASSESSED, |()| outcome.status))
}
