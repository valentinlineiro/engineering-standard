pub mod mapper;

use crate::checks::application::check_change::CheckChange;
use crate::checks::application::check_control::CheckControl;
use crate::checks::application::check_documentation::CheckDocumentation;
use std::io::Write;
use std::process::ExitCode;

pub struct Checks {
    pub documentation: CheckDocumentation,
    pub change: CheckChange,
    pub control: CheckControl,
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
        other => answer(compared((&checks, other))),
    }
}

fn compared(asked: (&Checks, &[&str])) -> mapper::Outcome {
    let (checks, words) = asked;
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
