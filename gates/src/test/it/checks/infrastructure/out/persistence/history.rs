use crate::scratch::{Run, based, committed, git, history, submodule};
use gate::checks::application::changes::Changes;
use gate::checks::application::check_change::CheckChange;
use gate::checks::application::check_control::CheckControl;
use gate::checks::domain::change::Change;
use gate::checks::domain::shared::Report;
use gate::checks::infrastructure::out::persistence::GitHistory;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

fn changed_rules(fixture: &str) -> Vec<&'static str> {
    let changes = GitHistory::new(history(fixture));
    let report = CheckChange::new(Box::new(changes)).run("base");
    let violations = report.expect("history is readable").violations;
    violations.iter().map(|found| found.rule).collect()
}

fn escalated_rules(fixture: &str) -> Vec<&'static str> {
    let changes = GitHistory::new(history(fixture));
    let report = CheckControl::new(Box::new(changes)).run("base");
    let violations = report.expect("history is readable").violations;
    violations.iter().map(|found| found.rule).collect()
}

#[test]
fn shouldEscalateWhenAControlFileIsMovedAway() {
    let expected = vec!["CTL-1"];
    let result = escalated_rules("CTL-1.rename");
    assert_eq!(result, expected);
}

#[test]
fn shouldEscalateWhenAHiddenSubmoduleIsAdded() {
    let changes = GitHistory::new(submodule("CTL-1.rename"));
    let report = CheckControl::new(Box::new(changes)).run("base");
    let found = report.expect("history is readable").violations;
    let expected = true;
    let result = found.iter().any(|violation| violation.path == "rules/sub");
    assert_eq!(result, expected);
}

const FULL: usize = 1000;

fn messages(found: Report) -> Vec<String> {
    let found = found.violations.into_iter();
    found.map(|violation| violation.message).collect()
}

fn bytes() -> PathBuf {
    let root = based("record-bytes");
    fs::write(root.join("changes/1.json"), [0xff]).expect("record");
    committed(&root);
    root
}

fn link() -> PathBuf {
    let root = based("record-link");
    symlink("{}", root.join("changes/1.json")).expect("link");
    committed(&root);
    root
}

/// A change of exactly the limit whose record git reads as `old.json` moved.
fn moved() -> PathBuf {
    let root = based("record-moved");
    let old = fs::read_to_string(root.join("old.json")).expect("old file");
    fs::remove_file(root.join("old.json")).expect("old file removed");
    fs::write(root.join("changes/1.json"), old.replace('5', "6")).expect("record");
    fs::write(root.join("page.txt"), "line\n".repeat(FULL - 1)).expect("page");
    committed(&root);
    root
}

fn change(root: PathBuf) -> Change {
    let changes = GitHistory::new(root);
    changes.since("base").expect("history is readable")
}

#[test]
fn shouldFaultTheRecordAloneWhenItIsNotText() {
    let expected = vec!["cannot be read: invalid utf-8 sequence of 1 bytes from index 0"];
    let result = messages(change(bytes()).recorded().form());
    assert_eq!(result, expected);
}

#[test]
fn shouldFaultTheRecordWhenItIsASymbolicLink() {
    let expected = vec!["not a regular file"];
    let result = messages(change(link()).recorded().form());
    assert_eq!(result, expected);
}

#[test]
fn shouldCountNoRecordWhenGitReadsItAsAMovedFile() {
    let expected: Vec<String> = Vec::new();
    let result = messages(change(moved()).oversize());
    assert_eq!(result, expected);
}

#[test]
fn shouldReadTheLinesTheBaseHeldWhenTheChangeAddsAnother() {
    let root = based("record-standing");
    fs::write(root.join("exceptions"), "old\n").expect("exceptions");
    committed(&root);
    git(Run {
        root: &root,
        arguments: &["tag", "-f", "base"],
    });
    fs::write(root.join("exceptions"), "old\nnew\n").expect("exceptions");
    committed(&root);
    let expected = vec!["old".to_string()];
    let result = GitHistory::new(root).standing("base");
    assert_eq!(result.expect("history is readable"), expected);
}
