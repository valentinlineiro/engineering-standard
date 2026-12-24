pub mod mapper;

use crate::docs::application::check_documentation::CheckDocumentation;
use std::io::Write;
use std::process::ExitCode;

pub fn serve(check: CheckDocumentation) -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let words: Vec<_> = arguments
        .iter()
        .map(|word| word.to_string_lossy())
        .collect();
    match words.join(" ").as_str() {
        "docs" => answer(mapper::outcome(check.run())),
        "--help" => answer(mapper::usage(mapper::PASS)),
        _ => answer(mapper::usage(mapper::NOT_ASSESSED)),
    }
}

fn answer(outcome: mapper::Outcome) -> ExitCode {
    let text = outcome.lines.join("\n");
    let written = writeln!(std::io::stdout(), "{text}");
    ExitCode::from(written.map_or(mapper::NOT_ASSESSED, |()| outcome.status))
}
