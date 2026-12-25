use gate::checks::domain::contents::{Tracked, binaries};

fn file(found: (&str, &[u8])) -> Tracked {
    Tracked {
        path: found.0.to_string(),
        blob: "0123".to_string(),
        bytes: found.1.to_vec(),
    }
}

fn reported(found: (&str, &[u8])) -> Vec<String> {
    let violations = binaries(&[file(found)]).violations.into_iter();
    violations.map(|violation| violation.path).collect()
}

#[test]
fn shouldReportFileWhenItHoldsANulByte() {
    let expected = vec!["a.bin".to_string()];
    let result = reported(("a.bin", b"a\0b"));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenItIsNotUtf8() {
    let expected = vec!["a.bin".to_string()];
    let result = reported(("a.bin", b"\xC3\x28"));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsEmpty() {
    let expected: Vec<String> = Vec::new();
    let result = reported(("a.txt", b""));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenFileIsAPng() {
    let expected: Vec<String> = Vec::new();
    let result = reported(("a.bin", b"\x89PNG\r\n\x1a\n\0"));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenOnlyItsContainerIsRiff() {
    let expected = vec!["a.avi".to_string()];
    let result = reported(("a.avi", b"RIFF\0\0\0\0AVI \0"));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenPathIsAFixture() {
    let expected: Vec<String> = Vec::new();
    let result = reported(("fixtures/a.bin", b"\0"));
    assert_eq!(result, expected);
}

#[test]
fn shouldNameTheBlobWhenFileIsReported() {
    let expected = vec!["a.bin 0123".to_string()];
    let violations = binaries(&[file(("a.bin", b"\0"))]).violations;
    let result: Vec<String> = violations.into_iter().map(|found| found.subject).collect();
    assert_eq!(result, expected);
}
