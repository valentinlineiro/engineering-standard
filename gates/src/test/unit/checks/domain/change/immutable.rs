use crate::kit::{ACCEPTED, messages};
use gate::checks::domain::change::{Change, Parts, Record};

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

fn checked(before: &str, after: String) -> Vec<String> {
    let record = Record {
        path: "docs/decisions/0001-x.md".to_string(),
        before: before.to_string(),
        after: Some(after),
    };
    let change = Change::new(Parts {
        paths: Vec::new(),
        records: vec![record],
        control: Vec::new(),
    });
    messages(change.check().violations)
}

#[test]
fn shouldReportEditWhenAcceptedStatusCarriesAComment() {
    let before = ACCEPTED.replace("accepted", "accepted # final");
    let expected = vec!["accepted record edited"];
    let result = checked(&before, before.replace("Text.", "Other."));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenTextFollowsTheReplacingNumber() {
    let after = superseded().replace("ADR-0002", "ADR-0002 never mind");
    let expected = vec!["accepted record edited"];
    let result = messages(edited(Some(after)).check().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenRetiringAddsASecondDate() {
    let after = superseded().replace("\n---\n#", "\ndate: and more prose\n---\n#");
    let expected = vec!["accepted record edited"];
    let result = messages(edited(Some(after)).check().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEditWhenTheNewDateIsProse() {
    let after = superseded().replace("2026-02-02", "whenever");
    let expected = vec!["accepted record edited"];
    let result = messages(edited(Some(after)).check().violations);
    assert_eq!(result, expected);
}
