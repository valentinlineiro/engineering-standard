use crate::kit::coverage::{Listed, Said, book, entry, evidence, found, moved, only, ran};
use gate::checks::domain::coverage::assess::{Evidence, Status};
use gate::checks::domain::coverage::{Book, Entry};

struct Lists {
    pending: Vec<Entry>,
    base: Option<Vec<Entry>>,
}

/// A nightly rule is outside `pr`, so only list faults show up.
fn listed(lists: Lists) -> Evidence {
    let Lists { pending, base } = lists;
    evidence(Book {
        base_rules: vec![moved("ARC-1")],
        pending: pending,
        base_pending: base,
        ..book(vec![moved("ARC-1")])
    })
}

fn until(date: &str) -> Vec<Entry> {
    vec![entry(Listed {
        id: "ARC-1",
        until: date,
    })]
}

#[test]
fn shouldFailWhenListedRuleHasACheck() {
    let expected = only(Said {
        status: Status::Fail,
        detail: "has a check, remove it from pending-rules",
    });
    let result = found(Evidence {
        ran: vec![ran(Vec::new())],
        ..evidence(Book {
            pending: vec![entry(Listed {
                id: "DOC-1",
                until: "2027-03-01",
            })],
            ..book(vec![moved("DOC-1")])
        })
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenListedRuleDoesNotExist() {
    let expected = only(Said {
        status: Status::Fail,
        detail: "listed rule does not exist",
    });
    let result = found(evidence(Book {
        pending: until("2027-03-01"),
        ..book(Vec::new())
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenKnownRuleIsAddedToTheList() {
    let expected = only(Said {
        status: Status::Fail,
        detail: "added to pending-rules",
    });
    let result = found(listed(Lists {
        pending: until("2027-03-01"),
        base: Some(Vec::new()),
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenDateMovesLater() {
    let expected = only(Said {
        status: Status::Fail,
        detail: "date moved later",
    });
    let result = found(listed(Lists {
        pending: until("2027-03-02"),
        base: Some(until("2027-03-01")),
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenNewDateIsBeyondTheLatest() {
    let expected = only(Said {
        status: Status::Fail,
        detail: "more than 180 days ahead",
    });
    let result = found(listed(Lists {
        pending: until("2027-07-01"),
        base: None,
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldAcceptEntryWhenRuleIsNewInTheChange() {
    let expected: Vec<(Status, String)> = Vec::new();
    let result = found(evidence(Book {
        base_rules: vec![moved("LAY-1")],
        pending: vec![
            entry(Listed {
                id: "LAY-1",
                until: "2027-03-01",
            }),
            entry(Listed {
                id: "ARC-1",
                until: "2027-03-01",
            }),
        ],
        base_pending: Some(vec![entry(Listed {
            id: "LAY-1",
            until: "2027-03-01",
        })]),
        ..book(vec![moved("ARC-1"), moved("LAY-1")])
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldAcceptListWhenBaseHasNone() {
    let expected: Vec<(Status, String)> = Vec::new();
    let result = found(listed(Lists {
        pending: until("2027-03-01"),
        base: None,
    }));
    assert_eq!(result, expected);
}
