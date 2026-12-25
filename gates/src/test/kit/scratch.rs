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
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(fixture);
    let root = std::env::temp_dir().join(format!("gate-{fixture}-{}", std::process::id()));
    let root = root.join(
        std::thread::current()
            .name()
            .unwrap_or("main")
            .replace(':', "-"),
    );
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("scratch folder");
    git((&root, &["init", "-q"]));
    commit((&source.join("before"), &root));
    git((&root, &["tag", "base"]));
    git((&root, &["rm", "-rq", "."]));
    commit((&source.join("after"), &root));
    root
}

/// A repository with nothing in it, of this process alone.
pub fn empty(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gate-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("scratch folder");
    git((&root, &["init", "-q"]));
    root
}

/// The history of a fixture plus a gitlink that `.gitmodules` asks git to ignore.
pub fn submodule(fixture: &str) -> PathBuf {
    let root = history(fixture);
    let hidden = "[submodule \"sub\"]\n\tpath = rules/sub\n\turl = ./sub\n\tignore = all\n";
    fs::write(root.join(".gitmodules"), hidden).expect("modules file");
    git((&root, &["add", ".gitmodules"]));
    let link = "160000,1111111111111111111111111111111111111111,rules/sub";
    git((&root, &["update-index", "--add", "--cacheinfo", link]));
    git((&root, &["commit", "-qm", "submodule"]));
    root
}

type Copy<'held> = (&'held Path, &'held Path);
type Run<'held> = (&'held Path, &'held [&'held str]);

fn commit(copy: Copy) {
    let (from, root) = copy;
    mirror((from, root));
    git((root, &["add", "-A"]));
    git((root, &["commit", "-qm", "state"]));
}

fn mirror(copy: Copy) {
    let (from, to) = copy;
    fs::create_dir_all(to).expect("folder");
    for entry in fs::read_dir(from).expect("fixture folder") {
        let path = entry.expect("fixture entry").path();
        let target = to.join(path.file_name().expect("name"));
        if path.is_dir() {
            mirror((&path, &target));
        } else {
            fs::copy(&path, &target).expect("copy");
        }
    }
}

pub fn git(run: Run) {
    let (root, arguments) = run;
    let mut command = Command::new("git");
    command.arg("-C").arg(root).args(IDENTITY).args(arguments);
    assert!(command.status().expect("git runs").success());
}
