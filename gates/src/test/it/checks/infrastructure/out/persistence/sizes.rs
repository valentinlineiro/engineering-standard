use crate::scratch::{Run, empty, git};
use gate::checks::application::changes::Changes;
use gate::checks::infrastructure::out::persistence::GitHistory;
use std::fs;
use std::path::Path;

fn lines(count: usize) -> String {
    (0..count)
        .map(|number| format!("line {number}\n"))
        .collect()
}

fn committed(root: &Path) {
    git(Run {
        root,
        arguments: &["add", "-A"],
    });
    git(Run {
        root,
        arguments: &["commit", "-qm", "state"],
    });
}

#[test]
fn shouldCountLinesDeletionsAndMovesWhenAChangeIsMeasured() {
    let root = empty("sizes");
    let write = |path: &str, text: String| fs::write(root.join(path), text).expect("file");
    write("edited", lines(3));
    write("moved", lines(5));
    write("deleted", lines(50));
    committed(&root);
    git(Run {
        root: &root,
        arguments: &["tag", "base"],
    });
    write("edited", lines(3).replace("line 1", "other"));
    fs::rename(root.join("moved"), root.join("elsewhere")).expect("rename");
    fs::remove_file(root.join("deleted")).expect("remove");
    write("added", lines(1000));
    write("Cargo.lock", "locked\n".repeat(70));
    write("binary", "a\0b".to_string());
    committed(&root);
    let change = GitHistory::new(root.clone())
        .since("base")
        .expect("history");
    let _ = fs::remove_dir_all(&root);
    let expected = vec!["1004 lines, limit 1000"];
    let violations = change.oversize().violations.into_iter();
    let result: Vec<String> = violations.map(|found| found.message).collect();
    assert_eq!(result, expected);
}
