use crate::scratch::{Run, empty, git};
use crate::told::told;
use gate::checks::application::repository::Repository;
use gate::checks::domain::contents::binaries;
use gate::checks::infrastructure::out::persistence::GitRepository;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

const BYTES: &[u8] = b"\x7fELF\0";

struct Written<'held> {
    name: &'held str,
    path: &'held str,
    bytes: &'held [u8],
}

fn written(found: Written<'_>) -> PathBuf {
    let Written { name, path, bytes } = found;
    let root = empty(name);
    fs::write(root.join(path), bytes).expect("file");
    git(Run {
        root: &root,
        arguments: &["add", "-A"],
    });
    root
}

fn binaries_of(root: PathBuf) -> usize {
    let files = GitRepository::new(root).tracked().expect("tracked");
    binaries(&files).violations.len()
}

fn lines_of(root: PathBuf) -> Result<Vec<String>, String> {
    told(GitRepository::new(root).exceptions())
}

#[test]
fn shouldReportTheStagedContentWhenTheWorkingCopyDiffers() {
    let expected = 1;
    let root = written(Written {
        name: "staged",
        path: "a.bin",
        bytes: BYTES,
    });
    fs::write(root.join("a.bin"), "text").expect("file");
    let result = binaries_of(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheStagedContentWhenTheWorkingCopyIsGone() {
    let expected = 1;
    let root = written(Written {
        name: "gone",
        path: "a.bin",
        bytes: BYTES,
    });
    fs::remove_file(root.join("a.bin")).expect("removed");
    let result = binaries_of(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBinaryWhenItIsTrackedAsALink() {
    let expected = 1;
    let root = written(Written {
        name: "link-blob",
        path: "a.bin",
        bytes: BYTES,
    });
    let blob = "120000,".to_string() + &blob_of(&root) + ",tool";
    git(Run {
        root: &root,
        arguments: &["rm", "-qf", "a.bin"],
    });
    git(Run {
        root: &root,
        arguments: &["update-index", "--add", "--cacheinfo", &blob],
    });
    let result = binaries_of(root);
    assert_eq!(result, expected);
}

fn blob_of(root: &Path) -> String {
    let files = GitRepository::new(root.to_path_buf()).tracked();
    files.expect("tracked").remove(0).blob
}

#[test]
fn shouldReadTheStagedExceptionsWhenTheFileIsGone() {
    let expected = Ok(vec!["bad".to_string()]);
    let root = written(Written {
        name: "lines",
        path: "exceptions",
        bytes: b"\xef\xbb\xbfbad\r\n",
    });
    fs::remove_file(root.join("exceptions")).expect("removed");
    let result = lines_of(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotReadExceptionsWhenItIsALink() {
    let expected = Err("exceptions: not a plain file".to_string());
    let root = empty("linked");
    symlink("nowhere", root.join("exceptions")).expect("link");
    git(Run {
        root: &root,
        arguments: &["add", "-A"],
    });
    let result = lines_of(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotReadExceptionsWhenItIsAFolder() {
    let expected = Err("exceptions: not a plain file".to_string());
    let root = empty("folder");
    fs::create_dir(root.join("exceptions")).expect("folder");
    fs::write(root.join("exceptions/a"), "a").expect("file");
    git(Run {
        root: &root,
        arguments: &["add", "-A"],
    });
    let result = lines_of(root);
    assert_eq!(result, expected);
}

fn broken_links(root: PathBuf) -> usize {
    let snapshot = GitRepository::new(root).snapshot().expect("snapshot");
    let found = snapshot.check().violations.into_iter();
    found.filter(|violation| violation.rule == "DOC-3").count()
}

#[test]
fn shouldCheckTheStagedDocumentWhenTheWorkingCopyDiffers() {
    let expected = 1;
    let root = written(Written {
        name: "documents",
        path: "notes.md",
        bytes: b"[a](gone.md)\n",
    });
    fs::write(root.join("notes.md"), "fine\n").expect("file");
    let result = broken_links(root);
    assert_eq!(result, expected);
}
