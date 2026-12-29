mod copies;
mod listing;

use crate::leaky::{Written, committed, line, run, seen, write};
use crate::scratch::empty;
use gate::checks::application::scanner::Scanner;
use gate::checks::infrastructure::out::secrets::Betterleaks;
use std::fs;

#[test]
fn shouldFindSecretWhenItWasCommittedAndThenDeleted() {
    let expected = vec!["a.rs committed"];
    let root = committed("secrets-deleted");
    run(&root)(&["rm", "-q", "a.rs"]);
    run(&root)(&["commit", "-qm", "removed"]);
    let result = seen(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindSecretWhenAddedWhileResolvingAMerge() {
    let expected = vec!["b.rs committed"];
    let root = empty("secrets-merge");
    let git = run(&root);
    git(&["commit", "-qm", "start", "--allow-empty"]);
    git(&["checkout", "-qb", "side"]);
    git(&["commit", "-qm", "side", "--allow-empty"]);
    git(&["checkout", "-q", "-"]);
    git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    let path = root.join("b.rs");
    write(Written {
        path,
        text: &line(),
    });
    git(&["add", "-A"]);
    git(&["commit", "-qm", "merge"]);
    let result = seen(root.clone());
    assert_eq!(result, expected);
}

#[test]
fn shouldFindSecretWhenItIsInACommitMessage() {
    let expected = vec!["- committed"];
    let root = empty("secrets-message");
    run(&root)(&["commit", "-qm", &line(), "--allow-empty"]);
    let result = seen(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindSecretWhenTheRepositoryAsksToIgnoreIt() {
    let expected = vec!["a.rs committed"];
    let root = empty("secrets-allowed");
    let text = format!("{} # betterleaks:allow gitleaks:allow\n", line().trim_end());
    let path = root.join("a.rs");
    write(Written { path, text: &text });
    let path = root.join(".betterleaks.toml");
    let text = "[[rules]]\nid = \"none\"\nregex = '''nothing'''\n";
    write(Written { path, text });
    let path = root.join(".gitattributes");
    write(Written {
        path,
        text: "a.rs -diff\n",
    });
    run(&root)(&["add", "-A"]);
    run(&root)(&["commit", "-qm", "state"]);
    let result = seen(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindNothingWhenTheRepositoryHoldsNoSecret() {
    let expected: Vec<String> = Vec::new();
    let root = empty("secrets-clean");
    let path = root.join("a.rs");
    write(Written {
        path,
        text: "fn main() {}\n",
    });
    run(&root)(&["add", "-A"]);
    run(&root)(&["commit", "-qm", "state"]);
    let result = seen(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindSecretWhenRunFromALinkedWorktree() {
    let expected = vec!["a.rs committed"];
    let root = committed("secrets-worktree");
    let linked = root.with_extension("linked");
    let _ = fs::remove_dir_all(&linked);
    let path = linked.to_str().expect("path");
    run(&root)(&["worktree", "add", "-q", "--detach", path]);
    let result = seen(linked.clone());
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCloneIsShallow() {
    let expected = Some("the clone is shallow, its history is not whole".to_string());
    let root = committed("secrets-origin");
    run(&root)(&["commit", "-qm", "second", "--allow-empty"]);
    let shallow = empty("secrets-shallow");
    let origin = format!("file://{}", root.display());
    run(&shallow)(&["pull", "-q", "--depth=1", &origin]);
    let result = Betterleaks::new(shallow).leaks().err();
    assert_eq!(result.map(|error| error.message), expected);
}
