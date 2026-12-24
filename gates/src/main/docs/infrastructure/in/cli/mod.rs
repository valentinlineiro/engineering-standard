pub mod mapper;

use crate::docs::application::check_documentation::CheckDocumentation;
use std::process::ExitCode;

const USAGE: &str = "usage: gate docs\n\nChecks the documentation rules of the repository in the current directory.\nExit status: 0 pass, 1 fail, 2 not assessed.";

pub fn serve(check: CheckDocumentation) -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.join(" ").as_str() {
        "docs" => answer(mapper::outcome(check.run())),
        "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(mapper::NOT_ASSESSED)
        }
    }
}

fn answer(outcome: mapper::Outcome) -> ExitCode {
    for line in outcome.lines {
        println!("{line}");
    }
    ExitCode::from(outcome.status)
}
