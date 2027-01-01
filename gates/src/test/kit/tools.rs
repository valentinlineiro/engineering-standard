//! Who reads a fixture: the real tool of the rule judged, silence for the rest.

use crate::fixtures::Judged;
use crate::linter::SilentLinter;
use crate::runner::SilentRunner;
use crate::scanner::SilentScanner;
use gate::checks::application::linter::Linter;
use gate::checks::application::run_phase::{Code, Toolchain};
use gate::checks::application::runner::Runner;
use gate::checks::application::scanner::Scanner;
use gate::checks::infrastructure::out::formatter::Rustfmt;
use gate::checks::infrastructure::out::language::Rust;
use gate::checks::infrastructure::out::linter::Clippy;
use gate::checks::infrastructure::out::persistence::GitRepository;
use gate::checks::infrastructure::out::runner::Nextest;
use gate::checks::infrastructure::out::secrets::Betterleaks;

/// The one rule judged by the pinned scanner, too slow to run on the others.
const SCANNED: &str = "SEC-1";

/// The one rule judged by the compiler, too slow to run on the others.
const COMPILED: &str = "ERR-3";

/// The rules judged by running the tests, too slow to run on the others.
const TESTED: [&str; 2] = ["TST-11", "LOOP-2"];

fn scanner(judged: Judged) -> Box<dyn Scanner> {
    let Judged { root, rule } = judged;
    if rule == SCANNED {
        Box::new(Betterleaks::new(root))
    } else {
        Box::new(SilentScanner)
    }
}

fn linter(judged: Judged) -> Box<dyn Linter> {
    let Judged { root, rule } = judged;
    if rule == COMPILED {
        Box::new(Clippy::new(root))
    } else {
        Box::new(SilentLinter)
    }
}

fn runner(judged: Judged) -> Box<dyn Runner> {
    let Judged { root, rule } = judged;
    if TESTED.contains(&rule.as_ref()) {
        Box::new(Nextest::new(root))
    } else {
        Box::new(SilentRunner)
    }
}

/// The tools of the language, real where the rule judged needs them.
fn toolchain(judged: Judged) -> Toolchain {
    let Judged { root, rule } = judged;
    let linter = linter(Judged {
        root: root.clone(),
        rule,
    });
    let runner = runner(Judged {
        root: root.clone(),
        rule,
    });
    Toolchain {
        formatter: Box::new(Rustfmt::new(root)),
        linter,
        runner,
    }
}

pub fn code(judged: Judged) -> Code {
    let Judged { root, rule } = judged;
    let scanner = scanner(Judged {
        root: root.clone(),
        rule,
    });
    Code {
        repository: Box::new(GitRepository::new(root.clone())),
        parser: Box::new(Rust),
        toolchain: toolchain(Judged { root, rule }),
        scanner,
    }
}
