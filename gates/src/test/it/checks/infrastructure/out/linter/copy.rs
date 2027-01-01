use crate::compiled::{DISCARDING, File, Layout, MANIFEST, overlapped};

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

#[test]
fn shouldAssessBothRunsWhenTwoOverlap() {
    let expected = [true, true];
    let result = overlapped(Layout {
        name: "overlapping",
        files: &SIMPLE,
        product: "p/",
    });
    assert_eq!(result, expected);
}
