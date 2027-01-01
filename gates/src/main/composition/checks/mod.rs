use crate::checks::application::check_change::CheckChange;
use crate::checks::application::check_control::CheckControl;
use crate::checks::application::check_documentation::CheckDocumentation;
use crate::checks::application::run_phase::RunPhase;
use crate::checks::application::{Code, Sources, Toolchain};
use crate::checks::infrastructure::r#in::cli::{self, Checks};
use crate::checks::infrastructure::out::clock::SystemClock;
use crate::checks::infrastructure::out::formatter::Rustfmt;
use crate::checks::infrastructure::out::language::Rust;
use crate::checks::infrastructure::out::linter::Clippy;
use crate::checks::infrastructure::out::persistence::{
    GitHistory, GitRepository, GitStandard, rooted,
};
use crate::checks::infrastructure::out::runner::Nextest;
use crate::checks::infrastructure::out::secrets::Betterleaks;
use std::path::PathBuf;
use std::process::ExitCode;

pub fn app() -> ExitCode {
    cli::serve(rooted(checks))
}

fn checks(root: PathBuf) -> Checks {
    Checks {
        documentation: CheckDocumentation::new(Box::new(GitRepository::new(root.clone()))),
        change: CheckChange::new(Box::new(GitHistory::new(root.clone()))),
        control: CheckControl::new(Box::new(GitHistory::new(root.clone()))),
        phase: run_phase(root),
    }
}

fn run_phase(root: PathBuf) -> RunPhase {
    RunPhase::new(Sources {
        code: Code {
            repository: Box::new(GitRepository::new(root.clone())),
            parser: Box::new(Rust),
            toolchain: Toolchain {
                formatter: Box::new(Rustfmt::new(root.clone())),
                linter: Box::new(Clippy::new(root.clone())),
                runner: Box::new(Nextest::new(root.clone())),
            },
            scanner: Box::new(Betterleaks::new(root.clone())),
        },
        changes: Box::new(GitHistory::new(root.clone())),
        rulebook: Box::new(GitStandard::new(root.clone())),
        clock: Box::new(SystemClock::default()),
    })
}
