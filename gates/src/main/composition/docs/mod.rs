use crate::docs::application::check_change::CheckChange;
use crate::docs::application::check_control::CheckControl;
use crate::docs::application::check_documentation::CheckDocumentation;
use crate::docs::infrastructure::r#in::cli::{self, Checks};
use crate::docs::infrastructure::out::persistence::{GitHistory, GitRepository, top_level};
use std::process::ExitCode;

pub fn app() -> ExitCode {
    let root = top_level();
    cli::serve(Checks {
        documentation: CheckDocumentation::new(Box::new(GitRepository::new(root.clone()))),
        change: CheckChange::new(Box::new(GitHistory::new(root.clone()))),
        control: CheckControl::new(Box::new(GitHistory::new(root))),
    })
}
