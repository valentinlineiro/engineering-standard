//! Who reads a fixture: the real tool of the rule judged, silence for the rest.

use crate::fixtures::Judged;
use crate::linter::SilentLinter;
use crate::scanner::SilentScanner;
use gate::checks::application::linter::Linter;
use gate::checks::application::run_phase::{Code, Toolchain};
use gate::checks::application::scanner::Scanner;
use gate::checks::infrastructure::out::formatter::Rustfmt;
use gate::checks::infrastructure::out::language::Rust;
use gate::checks::infrastructure::out::linter::Clippy;
use gate::checks::infrastructure::out::persistence::GitRepository;
use gate::checks::infrastructure::out::secrets::Betterleaks;

/// The one rule judged by the pinned scanner, too slow to run on the others.
const SCANNED: &str = "SEC-1";

/// The one rule judged by the compiler, too slow to run on the others.
const COMPILED: &str = "ERR-3";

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

pub fn code(judged: Judged) -> Code {
    let Judged { root, rule } = judged;
    let scanner = scanner(Judged {
        root: root.clone(),
        rule,
    });
    let linter = linter(Judged {
        root: root.clone(),
        rule,
    });
    Code {
        repository: Box::new(GitRepository::new(root.clone())),
        parser: Box::new(Rust),
        toolchain: Toolchain {
            formatter: Box::new(Rustfmt::new(root)),
            linter,
        },
        scanner,
    }
}
