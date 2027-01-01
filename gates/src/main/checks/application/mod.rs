pub mod changes;
pub mod check_change;
pub mod check_control;
pub mod check_documentation;
pub mod clock;
pub mod formatter;
pub mod linter;
pub mod parser;
pub mod repository;
pub mod rulebook;
pub mod run_phase;
pub mod runner;
pub mod scanner;

use changes::Changes;
use clock::Clock;
use formatter::Formatter;
use linter::Linter;
use parser::Parser;
use repository::Repository;
use rulebook::Rulebook;
use runner::Runner;
use scanner::Scanner;

pub struct Sources {
    pub code: Code,
    pub changes: Box<dyn Changes>,
    pub rulebook: Box<dyn Rulebook>,
    pub clock: Box<dyn Clock>,
}

/// The source of a repository and who reads its language.
pub struct Code {
    pub repository: Box<dyn Repository>,
    pub parser: Box<dyn Parser>,
    pub toolchain: Toolchain,
    pub scanner: Box<dyn Scanner>,
}

/// The tools of the language that read the code.
pub struct Toolchain {
    pub formatter: Box<dyn Formatter>,
    pub linter: Box<dyn Linter>,
    pub runner: Box<dyn Runner>,
}
