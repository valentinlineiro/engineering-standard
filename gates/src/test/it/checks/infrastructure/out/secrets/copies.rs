use crate::leaky::{Written, line, run, seen, token, write};
use crate::scratch::empty;
use std::fs;
use std::path::Path;

fn commit(root: &Path) {
    run(root)(&["add", "-A"]);
    run(root)(&["commit", "-qm", "state"]);
}

#[test]
fn shouldFindSecretWhenACommittedFileIsBinary() {
    let expected = vec!["a.bin committed"];
    let root = empty("secrets-binary");
    let text = format!("\0\0{}", line());
    let path = root.join("a.bin");
    write(Written { path, text: &text });
    commit(&root);
    let result = seen(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindSecretWhenItWasMovedOutOfTheFixtures() {
    let expected = vec!["fixtures/k.rs committed", "src/k.rs committed"];
    let root = empty("secrets-moved");
    let path = root.join("fixtures/k.rs");
    write(Written {
        path,
        text: &line(),
    });
    commit(&root);
    fs::create_dir(root.join("src")).expect("folder");
    run(&root)(&["mv", "fixtures/k.rs", "src/k.rs"]);
    commit(&root);
    let mut result = seen(root);
    result.sort();
    assert_eq!(result, expected);
}

#[test]
fn shouldFindSecretWhenItsContextArrivedInAnEarlierCommit() {
    let expected = vec!["a.yml committed"];
    let root = empty("secrets-context");
    let path = root.join("a.yml");
    let text = "password:\n";
    write(Written { path, text });
    commit(&root);
    let path = root.join("a.yml");
    let text = format!("password:\n  \"{}\"\n", &token()[4..]);
    write(Written { path, text: &text });
    commit(&root);
    let result = seen(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindSecretWhenTheFileIsUtf16() {
    let expected = vec!["a.txt committed"];
    let root = empty("secrets-wide");
    let units = format!("\u{feff}{}", line());
    let bytes: Vec<u8> = units.encode_utf16().flat_map(u16::to_le_bytes).collect();
    fs::write(root.join("a.txt"), bytes).expect("file");
    commit(&root);
    let result = seen(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldHideThePathWhenAFolderNameIsASecret() {
    let expected = vec!["(a path holding a secret) committed"];
    let root = empty("secrets-named");
    let path = root.join(token()).join("a.rs");
    write(Written {
        path,
        text: "fn a() {}\n",
    });
    commit(&root);
    let result = seen(root);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindSecretWhenItsBlobWasReplaced() {
    let expected = vec!["a.rs committed"];
    let root = empty("secrets-replaced");
    let path = root.join("a.rs");
    write(Written {
        path,
        text: &line(),
    });
    commit(&root);
    let path = root.join("b.rs");
    write(Written {
        path,
        text: "fn b() {}\n",
    });
    commit(&root);
    run(&root)(&["replace", "HEAD~1:a.rs", "HEAD:b.rs"]);
    let result = seen(root);
    assert_eq!(result, expected);
}
