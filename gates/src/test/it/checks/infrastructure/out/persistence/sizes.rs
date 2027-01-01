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
        let file = root.join(self.path);
        let folder = file.parent().expect("folder");
        fs::create_dir_all(folder).expect("folder");
        fs::write(file, &self.text).expect("file");
    }
}

fn on_the_base() -> Vec<Held> {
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
    vec![edited, moved, deleted]
}

/// A changed line, a new file, a lock and a binary.
fn in_the_change() -> Vec<Held> {
    let edited = Held {
        path: "edited",
        text: lines(3).replace("line 1", "other"),
    };
    let added = Held {
        path: "added",
        text: lines(1000),
    };
    let lock = Held {
        path: "gates/Cargo.lock",
        text: "locked\n".repeat(70),
    };
    let binary = Held {
        path: "binary",
        text: "a\0b".to_string(),
    };
    vec![edited, added, lock, binary]
}

/// Text an attribute calls binary, and a lock that is not the adapter's.
fn in_disguise() -> Vec<Held> {
    let hidden = Held {
        path: ".gitattributes",
        text: "added -diff\n".to_string(),
    };
    let elsewhere = Held {
        path: "notes/Cargo.lock",
        text: "lock\n".repeat(7),
    };
    vec![hidden, elsewhere]
}

fn based() -> PathBuf {
    let root = empty("sizes");
    on_the_base().iter().for_each(|file| file.written(&root));
    committed(&root);
    git(Run {
        root: &root,
        arguments: &["tag", "base"],
    });
    root
}

/// The base, then the change, with one file moved and one deleted.
fn changed() -> PathBuf {
    let root = based();
    let written = in_the_change().into_iter().chain(in_disguise());
    written.for_each(|file| file.written(&root));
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
    fs::remove_dir_all(&root).expect("removed");
    let expected = vec!["1012 lines, limit 1000"];
    let violations = change.oversize().violations.into_iter();
    let result: Vec<String> = violations.map(|found| found.message).collect();
    assert_eq!(result, expected);
}
