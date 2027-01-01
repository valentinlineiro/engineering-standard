mod cargo;
mod copy;
mod place;

use crate::compiled::{DISCARDING, File, Layout, MANIFEST, found};

const BROKEN: &str = "pub fn read() -> u8 {\n    missing()\n}\n";

const SIMPLE: [File; 2] = [
    File {
        path: "p/Cargo.toml",
        text: MANIFEST,
    },
    File {
        path: "p/src/lib.rs",
        text: DISCARDING,
    },
];

const UNCOMPILED: [File; 2] = [
    File {
        path: "p/Cargo.toml",
        text: MANIFEST,
    },
    File {
        path: "p/src/lib.rs",
        text: BROKEN,
    },
];

#[test]
fn shouldNameTheLinesWhenTheProductDiscardsErrors() {
    let expected = Ok(vec![
        "p/src/lib.rs:6".to_string(),
        "p/src/lib.rs:7".to_string(),
    ]);
    let result = found(Layout {
        name: "discarding",
        files: &SIMPLE,
        product: "p/",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenTheProductDoesNotCompile() {
    let expected: Result<Vec<String>, String> = Err("p/Cargo.toml does not compile: ".to_string()
        + "cannot find function `missing` in this scope");
    let result = found(Layout {
        name: "broken",
        files: &UNCOMPILED,
        product: "p/",
    });
    assert_eq!(result, expected);
}
