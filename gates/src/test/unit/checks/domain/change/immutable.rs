use crate::kit::{ACCEPTED, messages};
use gate::checks::domain::change::{Change, Parts, Record, Records};

fn record() -> Record {
    Record {
        path: "docs/decisions/0001-x.md".to_string(),
        before: ACCEPTED.to_string(),
        after: None,
    }
}

fn edited(after: &str) -> Change {
    changed(Record {
        after: Some(after.to_string()),
        ..record()
    })
}

fn deleted() -> Change {
    changed(record())
}

fn changed(record: Record) -> Change {
    Change::new(Parts {
        paths: Vec::new(),
        records: Records {
            decisions: vec![record],
            ..Records::default()
        },
        control: Vec::new(),
        sizes: Vec::new(),
    })
}

#[test]
fn shouldReportNothingWhenRecordIsUnchanged() {
    let expected: Vec<String> = Vec::new();
    let result = messages(edited(ACCEPTED).check().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportDeletionWhenRecordIsGone() {
    let expected = vec!["accepted record deleted or renamed"];
    let result = messages(deleted().check().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenBodyChanges() {
    let expected = vec!["accepted record edited"];
    let result = messages(
        edited(&ACCEPTED.replace("Text.", "Other."))
            .check()
            .violations,
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenOnlyTheDateChanges() {
    let expected = vec!["accepted record edited"];
    let result = messages(
        edited(&ACCEPTED.replace("01-01", "02-02"))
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
    let result = messages(edited(&superseded()).check().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenStatusGoesBackToProposed() {
    let expected = vec!["accepted record edited"];
    let result = messages(
        edited(&ACCEPTED.replace("accepted", "proposed"))
            .check()
            .violations,
    );
    assert_eq!(result, expected);
}

struct Edit<'held> {
    before: &'held str,
    after: String,
}

fn checked(edit: Edit<'_>) -> Vec<String> {
    let Edit { before, after } = edit;
    let record = Record {
        path: "docs/decisions/0001-x.md".to_string(),
        before: before.to_string(),
        after: Some(after),
    };
    let change = Change::new(Parts {
        paths: Vec::new(),
        records: Records {
            decisions: vec![record],
            ..Records::default()
        },
        control: Vec::new(),
        sizes: Vec::new(),
    });
    messages(change.check().violations)
}

fn commented() -> String {
    ACCEPTED.replace("accepted", "accepted # final")
}

#[test]
fn shouldReportEditWhenAcceptedStatusCarriesAComment() {
    let expected = vec!["accepted record edited"];
    let result = checked(Edit {
        before: &commented(),
        after: commented().replace("Text.", "Other."),
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenTextFollowsTheReplacingNumber() {
    let expected = vec!["accepted record edited"];
    let result = messages(
        edited(&superseded().replace("ADR-0002", "ADR-0002 never mind"))
            .check()
            .violations,
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenRetiringAddsASecondDate() {
    let expected = vec!["accepted record edited"];
    let result = messages(
        edited(&superseded().replace("\n---\n#", "\ndate: and more prose\n---\n#"))
            .check()
            .violations,
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenTheNewDateIsProse() {
    let expected = vec!["accepted record edited"];
    let result = messages(
        edited(&superseded().replace("2026-02-02", "whenever"))
            .check()
            .violations,
    );
    assert_eq!(result, expected);
}
