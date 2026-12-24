use crate::checks::application::check_change::CheckChange;
use crate::checks::application::check_control::CheckControl;
use crate::checks::application::check_documentation::CheckDocumentation;
use crate::checks::infrastructure::r#in::cli::{self, Checks};
use crate::checks::infrastructure::out::persistence::{GitHistory, GitRepository, top_level};
use std::process::ExitCode;

pub fn app() -> ExitCode {
    let root = top_level();
    cli::serve(Checks {
        documentation: CheckDocumentation::new(Box::new(GitRepository::new(root.clone()))),
        change: CheckChange::new(Box::new(GitHistory::new(root.clone()))),
        control: CheckControl::new(Box::new(GitHistory::new(root))),
    })
}
