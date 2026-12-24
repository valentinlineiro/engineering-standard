use crate::docs::application::check_documentation::CheckDocumentation;
use crate::docs::infrastructure::r#in::cli;
use crate::docs::infrastructure::out::persistence::GitRepository;
use std::process::ExitCode;

pub fn app() -> ExitCode {
    let repository = GitRepository::new(".".into());
    cli::serve(CheckDocumentation::new(Box::new(repository)))
}
