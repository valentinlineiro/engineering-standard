use super::{faults, line};

const VALUE: &str = "0000000000000000000000000000000000000000000000000000000000000000";
const BLOB: &str = "0000000000000000000000000000000000000000";
const NAMED: &str = "src/a.rs 0000000000000000000000000000000000000000000000000000000000000000";
const UNWRITTEN: &str = "line 1: the subject is not written as its rule states";

#[test]
fn shouldAcceptSecretWhenSubjectIsItsDigest() {
    let expected: Vec<String> = vec![];
    let result = faults(line(["SEC-1", VALUE, "-", "revoked"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseSecretWhenSubjectIsShorter() {
    let expected = vec![UNWRITTEN.to_string()];
    let result = faults(line(["SEC-1", BLOB, "-", "revoked"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseSecretWhenSubjectNamesAPath() {
    let expected = vec![UNWRITTEN.to_string()];
    let result = faults(line(["SEC-1", NAMED, "-", "revoked"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseSecretWhenItHasADate() {
    let expected = vec!["line 1: SEC-1 takes no date".to_string()];
    let result = faults(line(["SEC-1", VALUE, "2020-01-01", "revoked"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldAcceptRecordWhenSubjectIsItsPath() {
    let expected: Vec<String> = vec![];
    let result = faults(line(["LOOP-5", "changes/1.json", "-", "a secret"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseRecordWhenSubjectIsAnotherPath() {
    let expected = vec![UNWRITTEN.to_string()];
    let result = faults(line(["LOOP-5", "docs/a.md", "-", "a secret"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseRecordWhenItHasADate() {
    let expected = vec!["line 1: LOOP-5 takes no date".to_string()];
    let result = faults(line(["LOOP-5", "changes/1.json", "2020-01-01", "a secret"]));
    assert_eq!(result, expected);
}
