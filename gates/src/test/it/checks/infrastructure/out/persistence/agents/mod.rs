mod settings;

use crate::scratch::{Run, committed, empty, git};
use gate::checks::application::changes::Changes;
use gate::checks::infrastructure::out::persistence::GitHistory;
use std::fs;
use std::path::{Path, PathBuf};

const UNLISTED: &str = r##"{"environments":[{"name":"l","harness":{"name":"h","version":"1"},"models":[],"defined":[]}]}"##;
const LISTED: &str = r##"{"environments":[{"name":"l","harness":{"name":"h","version":"1"},"models":[],"tools":[],"skills":[],"plugins":[],"servers":[],"network":[],"secrets":[],"stop":"s","defined":[".claude/"]}]}"##;
const COMMAND: &str = ".claude/commands/x.md";

/// The files a commit writes, each with its text.
pub(super) type Files = &'static [(&'static str, &'static str)];

struct Written<'held> {
    root: &'held Path,
    files: Files,
}

fn write(written: Written<'_>) {
    let Written { root, files } = written;
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().expect("folder")).expect("folder");
        fs::write(path, text).expect("file");
    }
    committed(root);
}

/// The two states of a repository of this test.
pub(super) struct States {
    pub(super) name: &'static str,
    pub(super) base: Files,
    pub(super) change: Files,
}

/// The files AGT-8 reports for a change from one state to another.
fn unlisted(states: States) -> Vec<String> {
    let found = GitHistory::new(committed_states(states)).environments("base");
    let violations = found.expect("environments").unlisted().violations;
    violations
        .into_iter()
        .map(|violation| violation.path)
        .collect()
}

/// A repository holding the first state under `base` and the second on top.
pub(super) fn committed_states(states: States) -> PathBuf {
    let States { name, base, change } = states;
    let root = empty(name);
    let written = |files| {
        let root = root.as_path();
        write(Written { root, files });
    };
    written(base);
    git(Run {
        root: &root,
        arguments: &["tag", "base"],
    });
    written(change);
    root
}

#[test]
fn shouldReportTheFileWhenTheChangeDropsItsEntry() {
    let expected = vec![COMMAND.to_string()];
    let result = unlisted(States {
        name: "agents-dropped",
        base: &[("agents", LISTED), (COMMAND, "a")],
        change: &[("agents", UNLISTED)],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheChangeOnlyListsWhatTheBaseHeld() {
    let expected: Vec<String> = Vec::new();
    let result = unlisted(States {
        name: "agents-repaired",
        base: &[("agents", UNLISTED), (COMMAND, "a")],
        change: &[("agents", LISTED)],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheFileWhenTheChangeBringsItToABaseWithoutAgents() {
    let expected = vec![COMMAND.to_string()];
    let result = unlisted(States {
        name: "agents-adopted",
        base: &[("notes", "a")],
        change: &[("agents", LISTED), (COMMAND, "a")],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheFileIsAFixture() {
    let expected: Vec<String> = Vec::new();
    let result = unlisted(States {
        name: "agents-fixture",
        base: &[("agents", UNLISTED)],
        change: &[("fixtures/.claude/commands/x.md", "a")],
    });
    assert_eq!(result, expected);
}
