use crate::kit::coverage::{book, entry, evidence, found, moved, only, ran};
use gate::checks::domain::coverage::assess::{Evidence, Status};
use gate::checks::domain::coverage::{Book, Entry};

/// A nightly rule is outside `pr`, so only list faults show up.
fn listed(lists: (Vec<Entry>, Option<Vec<Entry>>)) -> Evidence {
    evidence(Book {
        base_rules: vec![moved("ARC-1")],
        pending: lists.0,
        base_pending: lists.1,
        ..book(vec![moved("ARC-1")])
    })
}

fn until(date: &str) -> Vec<Entry> {
    vec![entry(("ARC-1", date))]
}

#[test]
fn shouldFailWhenListedRuleHasACheck() {
    let expected = only((Status::Fail, "has a check, remove it from pending-rules"));
    let result = found(Evidence {
        ran: vec![ran(Vec::new())],
        ..evidence(Book {
            pending: vec![entry(("DOC-1", "2027-03-01"))],
            ..book(vec![moved("DOC-1")])
        })
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenListedRuleDoesNotExist() {
    let expected = only((Status::Fail, "listed rule does not exist"));
    let result = found(evidence(Book {
        pending: until("2027-03-01"),
        ..book(Vec::new())
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenKnownRuleIsAddedToTheList() {
    let expected = only((Status::Fail, "added to pending-rules"));
    let result = found(listed((until("2027-03-01"), Some(Vec::new()))));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenDateMovesLater() {
    let expected = only((Status::Fail, "date moved later"));
    let result = found(listed((until("2027-03-02"), Some(until("2027-03-01")))));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenNewDateIsBeyondTheLatest() {
    let expected = only((Status::Fail, "more than 180 days ahead"));
    let result = found(listed((until("2027-07-01"), None)));
    assert_eq!(result, expected);
}

#[test]
fn shouldAcceptEntryWhenRuleIsNewInTheChange() {
    let expected: Vec<(Status, String)> = Vec::new();
    let result = found(evidence(Book {
        base_rules: vec![moved("LAY-1")],
        pending: vec![
            entry(("LAY-1", "2027-03-01")),
            entry(("ARC-1", "2027-03-01")),
        ],
        base_pending: Some(vec![entry(("LAY-1", "2027-03-01"))]),
        ..book(vec![moved("ARC-1"), moved("LAY-1")])
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldAcceptListWhenBaseHasNone() {
    let expected: Vec<(Status, String)> = Vec::new();
    let result = found(listed((until("2027-03-01"), None)));
    assert_eq!(result, expected);
}
