use crate::compiled::{DISCARDING, File, Layout, MANIFEST, found};

const WORKSPACE: &str = "[workspace]\nmembers = [\"crates/a\"]\nresolver = \"3\"\n";

const NESTED: [File; 3] = [
    File {
        path: "back/Cargo.toml",
        text: WORKSPACE,
    },
    File {
        path: "back/crates/a/Cargo.toml",
        text: MANIFEST,
    },
    File {
        path: "back/crates/a/src/lib.rs",
        text: DISCARDING,
    },
];

const INCLUDING: &str = "#[path = \"../kit/k.rs\"]\npub mod k;\n";

const INCLUDED: [File; 3] = [
    File {
        path: "p/Cargo.toml",
        text: MANIFEST,
    },
    File {
        path: "p/src/lib.rs",
        text: INCLUDING,
    },
    File {
        path: "p/kit/k.rs",
        text: DISCARDING,
    },
];

const ROOTED: &str = "[package]\nname = \"sample\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[workspace]\nmembers = [\"crates/b\"]\n";

const DEPENDING: &str = "[package]\nname = \"b\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[dependencies]\nsample = { path = \"../..\" }\n";

const CLEAN: &str = "pub fn read() {}\n\n\n\n\n\n\n";

const UNDER_ROOT: [File; 4] = [
    File {
        path: "p/Cargo.toml",
        text: ROOTED,
    },
    File {
        path: "p/src/lib.rs",
        text: DISCARDING,
    },
    File {
        path: "p/crates/b/Cargo.toml",
        text: DEPENDING,
    },
    File {
        path: "p/crates/b/src/lib.rs",
        text: CLEAN,
    },
];

#[test]
fn shouldNameTheRootPackageWhenAMemberDependsOnIt() {
    let expected = Ok(vec![
        "p/src/lib.rs:6".to_string(),
        "p/src/lib.rs:7".to_string(),
    ]);
    let result = found(Layout {
        name: "rooted",
        files: &UNDER_ROOT,
        product: "p/crates/b/",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNameTheUnitWhenTheWorkspaceIsNested() {
    let expected = Ok(vec![
        "back/crates/a/src/lib.rs:6".to_string(),
        "back/crates/a/src/lib.rs:7".to_string(),
    ]);
    let result = found(Layout {
        name: "nested",
        files: &NESTED,
        product: "back/crates/a/",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNameTheUnitWhenAModuleIsIncludedByPath() {
    let expected = Ok(vec!["p/kit/k.rs:6".to_string(), "p/kit/k.rs:7".to_string()]);
    let result = found(Layout {
        name: "included",
        files: &INCLUDED,
        product: "p/",
    });
    assert_eq!(result, expected);
}
