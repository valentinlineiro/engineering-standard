use crate::clock::FixedClock;
use crate::scratch::{empty, git};
use gate::checks::application::clock::Clock;
use gate::checks::application::repository::Repository;
use gate::checks::domain::contents::binaries;
use gate::checks::domain::coverage::assess::Ran;
use gate::checks::domain::exception::applied;
use gate::checks::infrastructure::out::persistence::GitRepository;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

/// The rules SEC-14 and the exception rules fail on a fixture.
fn failed_rules(fixture: &str) -> Vec<&'static str> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let repository = GitRepository::new(root.join(fixture));
    let files = repository.tracked();
    let contents = Ran {
        rules: &["SEC-14"],
        outcome: files.map(|files| binaries(&files)),
    };
    let exceptions = repository.exceptions();
    let after = applied((exceptions, vec![contents], &FixedClock.window()));
    let reports = after.into_iter().map(|ran| ran.outcome.expect("assessed"));
    let violations = reports.flat_map(|report| report.violations);
    violations.map(|violation| violation.rule).collect()
}

#[test]
fn shouldFailNoRuleWhenFixtureIsSec14Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("SEC-14.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailSec14WhenFixtureIsSec14Fail() {
    let expected = vec!["SEC-14"];
    let result = failed_rules("SEC-14.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailNoRuleWhenFixtureIsExc1Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("EXC-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailExc1WhenFixtureIsExc1Fail() {
    let expected = vec!["EXC-1"];
    let result = failed_rules("EXC-1.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailNoRuleWhenFixtureIsExc2Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("EXC-2.pass");
    assert_eq!(result, expected);
}

/// SEC-14 takes no date, so a passed one is also malformed.
#[test]
fn shouldFailExc2WhenFixtureIsExc2Fail() {
    let expected = vec!["EXC-1", "EXC-2"];
    let result = failed_rules("EXC-2.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailNoRuleWhenFixtureIsExc3Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("EXC-3.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailExc3WhenFixtureIsExc3Fail() {
    let expected = vec!["EXC-3"];
    let result = failed_rules("EXC-3.fail");
    assert_eq!(result, expected);
}

const BYTES: &[u8] = b"\x7fELF\0";

fn written(found: (&str, &str, &[u8])) -> PathBuf {
    let (name, path, bytes) = found;
    let root = empty(name);
    fs::write(root.join(path), bytes).expect("file");
    git((&root, &["add", "-A"]));
    root
}

fn binaries_of(root: PathBuf) -> usize {
    let files = GitRepository::new(root).tracked().expect("tracked");
    binaries(&files).violations.len()
}

fn lines_of(root: PathBuf) -> Option<Vec<String>> {
    GitRepository::new(root).exceptions().ok()
}

#[test]
fn shouldReportTheStagedContentWhenTheWorkingCopyDiffers() {
    let expected = 1;
    let root = written(("staged", "a.bin", BYTES));
    fs::write(root.join("a.bin"), "text").expect("file");
    let result = binaries_of(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheStagedContentWhenTheWorkingCopyIsGone() {
    let expected = 1;
    let root = written(("gone", "a.bin", BYTES));
    fs::remove_file(root.join("a.bin")).expect("removed");
    let result = binaries_of(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBinaryWhenItIsTrackedAsALink() {
    let expected = 1;
    let root = written(("link-blob", "a.bin", BYTES));
    let blob = "120000,".to_string() + &blob_of(&root) + ",tool";
    git((&root, &["rm", "-qf", "a.bin"]));
    git((&root, &["update-index", "--add", "--cacheinfo", &blob]));
    let result = binaries_of(root);
    assert_eq!(result, expected);
}

fn blob_of(root: &Path) -> String {
    let files = GitRepository::new(root.to_path_buf()).tracked();
    files.expect("tracked").remove(0).blob
}

#[test]
fn shouldReadTheStagedExceptionsWhenTheFileIsGone() {
    let expected = Some(vec!["bad".to_string()]);
    let root = written(("lines", "exceptions", b"\xef\xbb\xbfbad\r\n"));
    fs::remove_file(root.join("exceptions")).expect("removed");
    let result = lines_of(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotReadExceptionsWhenItIsALink() {
    let expected = None;
    let root = empty("linked");
    symlink("nowhere", root.join("exceptions")).expect("link");
    git((&root, &["add", "-A"]));
    let result = lines_of(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotReadExceptionsWhenItIsAFolder() {
    let expected = None;
    let root = empty("folder");
    fs::create_dir(root.join("exceptions")).expect("folder");
    fs::write(root.join("exceptions/a"), "a").expect("file");
    git((&root, &["add", "-A"]));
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
    let root = written(("documents", "notes.md", b"[a](gone.md)\n"));
    fs::write(root.join("notes.md"), "fine\n").expect("file");
    let result = broken_links(root);
    assert_eq!(result, expected);
}
