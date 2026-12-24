use crate::docs::application::check_documentation::CheckDocumentation;
use crate::docs::infrastructure::r#in::cli;
use crate::docs::infrastructure::out::persistence::{GitRepository, top_level};
use std::process::ExitCode;

pub fn app() -> ExitCode {
    let repository = GitRepository::new(top_level());
    cli::serve(CheckDocumentation::new(Box::new(repository)))
}
