//! Every checked A and B rule, judged on its `.pass` and `.fail` fixtures.

use crate::clock::FixedClock;
use crate::rulebook::HookRulebook;
use crate::scanner::SilentScanner;
use crate::scratch::{history, tree};
use gate::checks::application::rulebook::{Asked, Rulebook};
use gate::checks::application::run_phase::{Code, RunPhase, Sources};
use gate::checks::application::scanner::Scanner;
use gate::checks::domain::coverage::assess::Status;
use gate::checks::infrastructure::out::formatter::Rustfmt;
use gate::checks::infrastructure::out::language::Rust;
use gate::checks::infrastructure::out::persistence::{GitHistory, GitRepository, GitStandard};
use gate::checks::infrastructure::out::secrets::Betterleaks;
use std::path::{Path, PathBuf};

/// The one rule whose failure is escalated to the human.
const ESCALATING: &str = "CTL-1";

/// The one rule no Rust source can break: no class extends a class.
const UNBREAKABLE: &str = "INH-1";

/// The one rule judged by the pinned scanner, too slow to run on the others.
const SCANNED: &str = "SEC-1";

struct Case {
    rule: String,
    name: String,
    expected: Status,
}

impl Case {
    fn passing(rule: &str) -> Self {
        Self {
            rule: rule.to_string(),
            name: format!("{rule}.pass"),
            expected: Status::Pass,
        }
    }

    fn failing(rule: &str) -> Self {
        let expected = if rule == ESCALATING {
            Status::Escalate
        } else {
            Status::Fail
        };
        Self {
            rule: rule.to_string(),
            name: format!("{rule}.fail"),
            expected,
        }
    }

    /// A fixture that would have to break a rule nothing can break.
    fn is_impossible(&self) -> bool {
        self.rule == UNBREAKABLE && self.expected != Status::Pass
    }

    /// What is wrong with the fixture, if anything.
    fn fault(&self) -> Option<String> {
        let folder = fixtures().join(&self.name);
        if !folder.is_dir() {
            return Some(format!("{}: missing", self.name));
        }
        let statuses = self.judged(&folder);
        let told = statuses.iter().all(|status| *status == self.expected);
        let wrong = statuses.is_empty() || !told;
        wrong.then(|| format!("{}: {statuses:?}", self.name))
    }

    /// What the gate says of the rule on a repository made of the fixture.
    fn judged(&self, folder: &Path) -> Vec<Status> {
        let changed = folder.join("before").is_dir();
        let root = if changed {
            history(&self.name)
        } else {
            tree(&self.name)
        };
        let asked = Asked {
            phase: "hook".to_string(),
            base: changed.then(|| "base".to_string()),
        };
        let run = RunPhase::new(sources(Judged {
            root,
            rule: &self.rule,
        }));
        let lines = run.run(&asked).expect("run");
        lines.into_iter().map(|line| line.status).collect()
    }
}

struct Judged<'held> {
    root: PathBuf,
    rule: &'held str,
}

fn sources(judged: Judged) -> Sources {
    let Judged { root, rule } = judged;
    Sources {
        code: code(Judged {
            root: root.clone(),
            rule,
        }),
        changes: Box::new(GitHistory::new(root)),
        rulebook: Box::new(HookRulebook(rule.to_string())),
        clock: Box::new(FixedClock),
    }
}

fn code(judged: Judged) -> Code {
    let Judged { root, rule } = judged;
    let scanner: Box<dyn Scanner> = if rule == SCANNED {
        Box::new(Betterleaks::new(root.clone()))
    } else {
        Box::new(SilentScanner)
    };
    Code {
        repository: Box::new(GitRepository::new(root.clone())),
        parser: Box::new(Rust),
        formatter: Box::new(Rustfmt::new(root)),
        scanner,
    }
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// The A and B rules of this repository that `pending-rules` does not list.
fn checked() -> Vec<String> {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let asked = Asked {
        phase: "hook".to_string(),
        base: None,
    };
    let book = GitStandard::new(repository).book(&asked).expect("rules");
    let pending: Vec<String> = book.pending.into_iter().map(|entry| entry.id).collect();
    let deterministic = book.rules.into_iter().filter(|rule| rule.class != "C");
    let ids = deterministic.map(|rule| rule.id);
    ids.filter(|id| !pending.contains(id)).collect()
}

/// The fixtures of the checked rules that are missing or judged otherwise.
pub fn misjudged() -> Vec<String> {
    let rules = checked();
    let cases = rules
        .iter()
        .flat_map(|rule| [Case::passing(rule), Case::failing(rule)]);
    let breakable = cases.filter(|case| !case.is_impossible());
    breakable.filter_map(|case| case.fault()).collect()
}
