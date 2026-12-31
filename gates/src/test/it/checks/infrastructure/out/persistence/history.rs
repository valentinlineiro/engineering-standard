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
    let expected = vec!["cannot be read"];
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

const PROOF: &str = r#"{"asked": "a", "done": [{"criterion": "c", "evidence": "e"}], "scope": ["a"], "source": {"ref": "r"}}"#;

/// What happens to a record the base holds.
struct Amending {
    name: &'static str,
    after: Option<String>,
}

/// A repository whose base holds one record.
fn holding(name: &str) -> PathBuf {
    let root = based(name);
    fs::write(root.join("changes/1.json"), PROOF).expect("record");
    committed(&root);
    git(Run {
        root: &root,
        arguments: &["tag", "-f", "base"],
    });
    root
}

fn amending(asked: Amending) -> Vec<String> {
    let Amending { name, after } = asked;
    let root = holding(name);
    let path = root.join("changes/1.json");
    match after {
        Some(text) => fs::write(&path, text).expect("record"),
        None => fs::remove_file(&path).expect("record removed"),
    }
    committed(&root);
    let violations = change(root).recorded().form().violations;
    let amended = violations
        .into_iter()
        .filter(|found| found.rule == "LOOP-5");
    amended.map(|found| found.subject).collect()
}

#[test]
fn shouldKeepTheProofWhenOnlyWhatWasAskedChanges() {
    let expected = vec!["changes/1.json"];
    let after = Some(PROOF.replace(r#""a","#, r#""b","#));
    let result = amending(Amending {
        name: "record-asked",
        after,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldLoseTheProofWhenTheEvidenceChanges() {
    let expected = vec![""];
    let after = Some(PROOF.replace(r#""e""#, r#""f""#));
    let result = amending(Amending {
        name: "record-evidence",
        after,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldLoseTheProofWhenAReplacedLineIsAdded() {
    let expected = vec![""];
    let after = Some(PROOF.replace(r#""scope""#, r#""replaces": ["x"], "scope""#));
    let result = amending(Amending {
        name: "record-replaces",
        after,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldLoseTheProofWhenTheRecordIsDeleted() {
    let expected = vec![""];
    let result = amending(Amending {
        name: "record-deleted",
        after: None,
    });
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

#[test]
fn shouldAllowAnEmptyListWhenTheFieldWasAbsent() {
    let expected = vec!["changes/1.json"];
    let after = Some(PROOF.replace(r#""scope""#, r#""replaces": [], "scope""#));
    let result = amending(Amending {
        name: "record-empty-list",
        after,
    });
    assert_eq!(result, expected);
}

/// The subjects LOOP-5 names once the one record of the base is replaced.
fn replaced(name: &str) -> Vec<String> {
    let root = holding(name);
    let path = root.join("changes/1.json");
    fs::remove_file(&path).expect("record removed");
    symlink("{}", &path).expect("link");
    committed(&root);
    let violations = change(root).recorded().form().violations;
    let amended = violations
        .into_iter()
        .filter(|found| found.rule == "LOOP-5");
    amended.map(|found| found.subject).collect()
}

#[test]
fn shouldLoseTheProofWhenTheRecordBecomesALink() {
    let expected = vec![""];
    let result = replaced("record-type");
    assert_eq!(result, expected);
}

/// The same, for a record of the base that is not text.
fn rewritten(name: &str) -> Vec<String> {
    let root = based(name);
    let path = root.join("changes/1.json");
    fs::write(&path, [0xff]).expect("record");
    committed(&root);
    git(Run {
        root: &root,
        arguments: &["tag", "-f", "base"],
    });
    fs::write(&path, PROOF).expect("record");
    committed(&root);
    let violations = change(root).recorded().form().violations;
    let amended = violations
        .into_iter()
        .filter(|found| found.rule == "LOOP-5");
    amended.map(|found| found.subject).collect()
}

#[test]
fn shouldLoseTheProofWhenTheBaseRecordCannotBeRead() {
    let expected = vec![""];
    let result = rewritten("record-base-bytes");
    assert_eq!(result, expected);
}
