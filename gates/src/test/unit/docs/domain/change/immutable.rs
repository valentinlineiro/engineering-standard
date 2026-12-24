use crate::kit::{ACCEPTED, messages};
use gate::docs::domain::change::{Change, Parts, Record};

fn edited(after: Option<String>) -> Change {
    let record = Record {
        path: "docs/decisions/0001-x.md".to_string(),
        before: ACCEPTED.to_string(),
        after,
    };
    Change::new(Parts {
        paths: Vec::new(),
        records: vec![record],
        control: Vec::new(),
    })
}

#[test]
fn shouldReportNothingWhenRecordIsUnchanged() {
    let expected: Vec<String> = Vec::new();
    let result = messages(edited(Some(ACCEPTED.to_string())).check().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportDeletionWhenRecordIsGone() {
    let expected = vec!["accepted record deleted or renamed"];
    let result = messages(edited(None).check().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenBodyChanges() {
    let expected = vec!["accepted record edited"];
    let result = messages(
        edited(Some(ACCEPTED.replace("Text.", "Other.")))
            .check()
            .violations,
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenOnlyTheDateChanges() {
    let expected = vec!["accepted record edited"];
    let result = messages(
        edited(Some(ACCEPTED.replace("01-01", "02-02")))
            .check()
            .violations,
    );
    assert_eq!(result, expected);
}

fn superseded() -> String {
    let replaced = ACCEPTED.replace("accepted", "superseded by ADR-0002");
    replaced.replace("01-01", "02-02")
}

#[test]
fn shouldReportNothingWhenRecordIsSupersededWithANewDate() {
    let expected: Vec<String> = Vec::new();
    let result = messages(edited(Some(superseded())).check().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenStatusGoesBackToProposed() {
    let expected = vec!["accepted record edited"];
    let result = messages(
        edited(Some(ACCEPTED.replace("accepted", "proposed")))
            .check()
            .violations,
    );
    assert_eq!(result, expected);
}
