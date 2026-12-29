use crate::leaky::{Written, line, run, seen, staged, write};
use crate::scratch::empty;

#[test]
fn shouldFindSecretWhenStagedInARepositoryWithoutCommits() {
    let expected = vec!["a.rs staged"];
    let result = seen(staged("secrets-unborn"));
    assert_eq!(result, expected);
}

#[test]
fn shouldFindSecretWhenTheFileIsALockfile() {
    let expected = vec!["package-lock.json staged"];
    let root = empty("secrets-lockfile");
    let path = root.join("package-lock.json");
    write(Written {
        path,
        text: &line(),
    });
    run(&root)(&["add", "-A"]);
    let result = seen(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldScanStagedFilesWhenOneIsASubmoduleAndAPathHasSpaces() {
    let expected = vec!["dir with space/a b.rs staged"];
    let root = empty("secrets-odd");
    let path = root.join("dir with space/a b.rs");
    write(Written {
        path,
        text: &line(),
    });
    run(&root)(&["add", "-A"]);
    let link = "160000,1111111111111111111111111111111111111111,sub";
    run(&root)(&["update-index", "--add", "--cacheinfo", link]);
    let result = seen(root);
    assert_eq!(result, expected);
}
