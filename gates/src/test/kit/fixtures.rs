//! Every checked A and B rule, judged on its `.pass` and `.fail` fixtures.

use crate::changes::StatedChanges;
use crate::clock::{FixedClock, StatedClock};
use crate::rulebook::HookRulebook;
use crate::scanner::SilentScanner;
use crate::scratch::{history, tree};
use gate::checks::application::rulebook::{Asked, Rulebook};
use gate::checks::application::run_phase::{Code, RunPhase, Sources};
use gate::checks::application::scanner::Scanner;
use gate::checks::domain::coverage::assess::{Line, Status};
use gate::checks::infrastructure::out::formatter::Rustfmt;
use gate::checks::infrastructure::out::language::Rust;
use gate::checks::infrastructure::out::persistence::{GitHistory, GitRepository, GitStandard};
use gate::checks::infrastructure::out::secrets::Betterleaks;
use std::fs;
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

    /// What is wrong with the fixture, if anything.
    fn fault(&self) -> Option<String> {
        let folder = fixtures().join(&self.name);
        if self.rule == UNBREAKABLE && self.expected != Status::Pass {
            let stray = folder.exists();
            return stray.then(|| format!("{}: nothing can break its rule", self.name));
        }
        if !folder.is_dir() {
            return Some(format!("{}: missing", self.name));
        }
        self.misread(&folder)
    }

    /// The fixture says one thing of its rule, once.
    fn misread(&self, folder: &Path) -> Option<String> {
        let lines = self.judged(folder);
        if matches!(lines.as_slice(), [line] if line.status == self.expected) {
            return None;
        }
        let said = lines.iter();
        let said = said.map(|line| format!("{:?} {}", line.status, line.detail));
        let said: Vec<String> = said.collect();
        Some(format!("{}: {said:?}", self.name))
    }

    /// What the gate says of the rule on a repository made of the fixture.
    fn judged(&self, folder: &Path) -> Vec<Line> {
        let changed = folder.join("before").is_dir();
        let stated = Stated::read(folder);
        let root = if changed {
            history(&self.name)
        } else {
            tree(&self.name)
        };
        let asked = Asked {
            phase: "hook".to_string(),
            base: (changed || stated.sizes.is_some()).then(|| "base".to_string()),
            triggered: stated.clock.is_some().then_some(0),
        };
        let measured = stated.sources(sources(Judged {
            root: root.clone(),
            rule: &self.rule,
        }));
        let run = RunPhase::new(measured);
        let lines = run.run(&asked);
        discard(&root);
        lines.unwrap_or_else(|error| panic!("{}: {}", self.name, error.message))
    }
}

/// The values a fixture states instead of making them: the lines of each file
/// in `sizes`, the moments the clock reads in `clock`.
struct Stated {
    sizes: Option<String>,
    clock: Option<String>,
}

impl Stated {
    fn read(folder: &Path) -> Self {
        Self {
            sizes: fs::read_to_string(folder.join("sizes")).ok(),
            clock: fs::read_to_string(folder.join("clock")).ok(),
        }
    }

    fn sources(&self, mut sources: Sources) -> Sources {
        if let Some(sizes) = &self.sizes {
            let sizes = sizes.lines().map(|line| {
                let (lines, path) = line.split_once(' ').expect("lines and path");
                (path.to_string(), lines.parse().expect("lines"))
            });
            sources.changes = Box::new(StatedChanges(sizes.collect()));
        }
        if let Some(clock) = &self.clock {
            let moments = clock.lines().map(|line| line.parse().expect("seconds"));
            let moments: Vec<u64> = moments.collect();
            sources.clock = Box::new(StatedClock::of(&moments));
        }
        sources
    }
}

/// Removes a scratch repository, and its folder once no other test is in it.
fn discard(root: &Path) {
    let _ = fs::remove_dir_all(root);
    let _ = root.parent().map(fs::remove_dir);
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

/// The A and B rules of this repository that `pending-rules` does not list, as
/// committed: a rule taken off the list shows here only after its commit.
fn checked() -> Vec<String> {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let asked = Asked {
        phase: "hook".to_string(),
        base: None,
        triggered: None,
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
    cases.filter_map(|case| case.fault()).collect()
}
