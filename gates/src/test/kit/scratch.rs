use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const IDENTITY: [&str; 6] = [
    "-c",
    "user.name=fixture",
    "-c",
    "user.email=fixture@example.invalid",
    "-c",
    "commit.gpgsign=false",
];

pub fn history(fixture: &str) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let source = source.join(fixture);
    let root = scratch(fixture);
    let run = |arguments| {
        let root = &root;
        git(Run { root, arguments });
    };
    let commit_of = |state| {
        let (from, to) = (&source.join(state), &root);
        commit(Copied { from, to });
    };
    run(&["init", "-q"]);
    commit_of("before");
    run(&["tag", "base"]);
    run(&["rm", "-rq", "."]);
    commit_of("after");
    root
}

const OLD: &str = "{\n\"a\": 1,\n\"b\": 2,\n\"c\": 3,\n\"d\": 4,\n\"e\": 5\n}\n";

/// A repository whose base lists a control path and holds `old.json`, with an
/// empty `changes/` for the change to fill.
pub fn based(name: &str) -> PathBuf {
    let root = empty(name);
    fs::write(root.join("control-paths"), "gates/\n").expect("control paths");
    fs::write(root.join("old.json"), OLD).expect("old file");
    committed(&root);
    git(Run {
        root: &root,
        arguments: &["tag", "base"],
    });
    fs::create_dir_all(root.join("changes")).expect("records folder");
    root
}

pub fn committed(root: &Path) {
    git(Run {
        root,
        arguments: &["add", "-A"],
    });
    git(Run {
        root,
        arguments: &["commit", "-qm", "state"],
    });
}

/// One commit holding the fixture as it is.
pub fn tree(fixture: &str) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let source = source.join(fixture);
    let root = scratch(fixture);
    git(Run {
        root: &root,
        arguments: &["init", "-q"],
    });
    commit(Copied {
        from: &source,
        to: &root,
    });
    root
}

/// Removes the folder an earlier run left.
pub fn cleared(folder: &Path) {
    if folder.exists() {
        fs::remove_dir_all(folder).expect("cleared folder");
    }
}

/// A folder of this test alone, empty.
fn scratch(fixture: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gate-{fixture}-{}", std::process::id()));
    let thread = std::thread::current();
    let root = root.join(thread.name().unwrap_or("main").replace(':', "-"));
    cleared(&root);
    fs::create_dir_all(&root).expect("scratch folder");
    root
}

/// A repository with nothing in it, of this process alone.
pub fn empty(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gate-{name}-{}", std::process::id()));
    cleared(&root);
    fs::create_dir_all(&root).expect("scratch folder");
    git(Run {
        root: &root,
        arguments: &["init", "-q"],
    });
    root
}

/// The history of a fixture plus a gitlink that `.gitmodules` asks git to ignore.
pub fn submodule(fixture: &str) -> PathBuf {
    let root = history(fixture);
    let hidden = "[submodule \"sub\"]\n\tpath = rules/sub\n\turl = ./sub\n\tignore = all\n";
    fs::write(root.join(".gitmodules"), hidden).expect("modules file");
    git(Run {
        root: &root,
        arguments: &["add", ".gitmodules"],
    });
    let link = "160000,1111111111111111111111111111111111111111,rules/sub";
    git(Run {
        root: &root,
        arguments: &["update-index", "--add", "--cacheinfo", link],
    });
    git(Run {
        root: &root,
        arguments: &["commit", "-qm", "submodule"],
    });
    root
}

struct Copied<'held> {
    from: &'held Path,
    to: &'held Path,
}

/// The arguments of a git command and where it runs.
pub struct Run<'held> {
    pub root: &'held Path,
    pub arguments: &'held [&'held str],
}

fn commit(copy: Copied) {
    let Copied { from, to: root } = copy;
    mirror(Copied { from, to: root });
    git(Run {
        root,
        arguments: &["add", "-Af"],
    });
    git(Run {
        root,
        arguments: &["commit", "-qm", "state"],
    });
}

fn mirror(copy: Copied) {
    let Copied { from, to } = copy;
    fs::create_dir_all(to).expect("folder");
    let entries = fs::read_dir(from);
    let entries = entries.expect("fixture folder");
    for entry in entries {
        let path = entry.expect("fixture entry").path();
        let target = to.join(path.file_name().expect("name"));
        if path.is_dir() {
            mirror(Copied {
                from: &path,
                to: &target,
            });
        } else {
            fs::copy(&path, &target).expect("copy");
        }
    }
}

pub fn git(run: Run) {
    let Run { root, arguments } = run;
    let mut command = Command::new("git");
    command.arg("-C").arg(root).args(IDENTITY).args(arguments);
    assert!(command.status().expect("git runs").success());
}
