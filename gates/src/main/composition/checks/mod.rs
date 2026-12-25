use crate::checks::application::check_change::CheckChange;
use crate::checks::application::check_control::CheckControl;
use crate::checks::application::check_documentation::CheckDocumentation;
use crate::checks::application::run_phase::{RunPhase, Sources};
use crate::checks::infrastructure::r#in::cli::{self, Checks};
use crate::checks::infrastructure::out::clock::SystemClock;
use crate::checks::infrastructure::out::format::Rustfmt;
use crate::checks::infrastructure::out::persistence::{
    GitHistory, GitRepository, GitStandard, top_level,
};
use std::path::PathBuf;
use std::process::ExitCode;

pub fn app() -> ExitCode {
    let root = top_level();
    cli::serve(Checks {
        documentation: CheckDocumentation::new(Box::new(GitRepository::new(root.clone()))),
        change: CheckChange::new(Box::new(GitHistory::new(root.clone()))),
        control: CheckControl::new(Box::new(GitHistory::new(root.clone()))),
        phase: run_phase(root),
    })
}

fn run_phase(root: PathBuf) -> RunPhase {
    RunPhase::new(Sources {
        repository: Box::new(GitRepository::new(root.clone())),
        changes: Box::new(GitHistory::new(root.clone())),
        rulebook: Box::new(GitStandard::new(root.clone())),
        clock: Box::new(SystemClock),
        formatter: Box::new(Rustfmt::new(root)),
    })
}
