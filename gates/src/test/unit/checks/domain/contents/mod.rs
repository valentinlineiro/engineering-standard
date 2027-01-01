mod media;
use gate::checks::domain::contents::{Tracked, binaries};

struct Held<'held> {
    path: &'held str,
    bytes: &'held [u8],
}

fn file(found: Held<'_>) -> Tracked {
    let Held { path, bytes } = found;
    Tracked {
        path: path.to_string(),
        blob: "0123".to_string(),
        link: false,
        bytes: bytes.to_vec(),
    }
}

fn reported(found: Held<'_>) -> Vec<String> {
    let Held { path: _, bytes: _ } = found;
    let violations = binaries(&[file(found)]).violations.into_iter();
    violations.map(|violation| violation.path).collect()
}

#[test]
fn shouldReportFileWhenItHoldsANulByte() {
    let expected = vec!["a.bin".to_string()];
    let result = reported(Held {
        path: "a.bin",
        bytes: b"a\0b",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenItIsNotUtf8() {
    let expected = vec!["a.bin".to_string()];
    let result = reported(Held {
        path: "a.bin",
        bytes: b"\xC3\x28",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsEmpty() {
    let expected: Vec<String> = Vec::new();
    let result = reported(Held {
        path: "a.txt",
        bytes: b"",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenPathIsAFixture() {
    let expected: Vec<String> = Vec::new();
    let result = reported(Held {
        path: "fixtures/a.bin",
        bytes: b"\0",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNameTheBlobWhenFileIsReported() {
    let expected = vec!["a.bin 0123".to_string()];
    let result: Vec<String> = binaries(&[file(Held {
        path: "a.bin",
        bytes: b"\0",
    })])
    .violations
    .into_iter()
    .map(|found| found.subject)
    .collect();
    assert_eq!(result, expected);
}
