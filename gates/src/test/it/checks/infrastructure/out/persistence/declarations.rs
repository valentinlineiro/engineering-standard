use crate::scratch::{Run, based, committed, git};
use gate::checks::application::changes::Changes;
use gate::checks::domain::change::Change;
use gate::checks::infrastructure::out::persistence::GitHistory;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

fn read(root: PathBuf) -> Change {
    let changes = GitHistory::new(root);
    changes.since("base").expect("history is readable")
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
    let violations = read(root).recorded().form().violations;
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
    let violations = read(root).recorded().form().violations;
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
    let violations = read(root).recorded().form().violations;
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
