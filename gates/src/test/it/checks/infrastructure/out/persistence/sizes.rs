use crate::scratch::{Run, empty, git};
use gate::checks::application::changes::Changes;
use gate::checks::infrastructure::out::persistence::GitHistory;
use std::fs;
use std::path::{Path, PathBuf};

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

/// A file of the scratch repository and what it holds.
struct Held {
    path: &'static str,
    text: String,
}

impl Held {
    fn written(&self, root: &Path) {
        fs::write(root.join(self.path), &self.text).expect("file");
    }
}

/// An edited, a moved and a deleted file on the base.
fn based() -> PathBuf {
    let root = empty("sizes");
    let edited = Held {
        path: "edited",
        text: lines(3),
    };
    let moved = Held {
        path: "moved",
        text: lines(5),
    };
    let deleted = Held {
        path: "deleted",
        text: lines(50),
    };
    [edited, moved, deleted]
        .iter()
        .for_each(|file| file.written(&root));
    committed(&root);
    git(Run {
        root: &root,
        arguments: &["tag", "base"],
    });
    root
}

/// One line changed, a move, a deletion, a new file, a lock and a binary.
fn changed() -> PathBuf {
    let root = based();
    let edited = Held {
        path: "edited",
        text: lines(3).replace("line 1", "other"),
    };
    let added = Held {
        path: "added",
        text: lines(1000),
    };
    let lock = Held {
        path: "Cargo.lock",
        text: "locked\n".repeat(70),
    };
    let binary = Held {
        path: "binary",
        text: "a\0b".to_string(),
    };
    [edited, added, lock, binary]
        .iter()
        .for_each(|file| file.written(&root));
    fs::rename(root.join("moved"), root.join("elsewhere")).expect("rename");
    fs::remove_file(root.join("deleted")).expect("remove");
    committed(&root);
    root
}

#[test]
fn shouldCountLinesDeletionsAndMovesWhenAChangeIsMeasured() {
    let root = changed();
    let change = GitHistory::new(root.clone())
        .since("base")
        .expect("history");
    let _ = fs::remove_dir_all(&root);
    let expected = vec!["1004 lines, limit 1000"];
    let violations = change.oversize().violations.into_iter();
    let result: Vec<String> = violations.map(|found| found.message).collect();
    assert_eq!(result, expected);
}
