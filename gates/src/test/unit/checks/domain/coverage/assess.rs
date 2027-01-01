use crate::kit::coverage::{
    Checked, Listed, Said, book, entry, evidence, found, moved, only, ran, rule, unreadable,
    violation, with_check,
};
use gate::checks::domain::coverage::Book;
use gate::checks::domain::coverage::assess::{Evidence, Ran, Status, passing};
use gate::checks::domain::shared::Report;
use std::collections::BTreeSet;

fn listed(until: &str) -> Evidence {
    evidence(Book {
        pending: vec![entry(Listed { id: "ARC-1", until })],
        ..book(vec![rule("ARC-1")])
    })
}

#[test]
fn shouldEscalateWhenRuleIsDeletedByTheChange() {
    let expected = only(Said {
        status: Status::Escalate,
        detail: "removed by this change",
    });
    let result = found(evidence(Book {
        base_rules: vec![rule("ARC-1")],
        ..book(Vec::new())
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenCheckedRuleIsViolated() {
    let expected = only(Said {
        status: Status::Fail,
        detail: "a.md: bad",
    });
    let result = found(with_check(Checked {
        id: "DOC-1",
        check: ran(vec![violation("DOC-1")]),
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldEscalateWhenControlPathChanged() {
    let expected = only(Said {
        status: Status::Escalate,
        detail: "a.md: bad",
    });
    let result = found(with_check(Checked {
        id: "CTL-1",
        check: ran(vec![violation("CTL-1")]),
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenCheckCouldNotRun() {
    let expected = only(Said {
        status: Status::NotAssessed,
        detail: "boom",
    });
    let result = found(with_check(Checked {
        id: "DOC-1",
        check: unreadable(),
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWhenCheckedRuleIsClean() {
    let expected = only(Said {
        status: Status::Pass,
        detail: "",
    });
    let result = found(with_check(Checked {
        id: "DOC-1",
        check: ran(Vec::new()),
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldStayPendingWhenDateIsToday() {
    let expected = only(Said {
        status: Status::Pending,
        detail: "until 2027-01-01",
    });
    let result = found(listed("2027-01-01"));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenPendingDateHasPassed() {
    let expected = only(Said {
        status: Status::Fail,
        detail: "pending date passed",
    });
    let result = found(listed("2026-12-31"));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenRuleIsNeitherCheckedNorListed() {
    let expected = only(Said {
        status: Status::NotAssessed,
        detail: "no check",
    });
    let result = found(evidence(book(vec![rule("ARC-1")])));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportRuleWhenChangeMovesItToNightly() {
    let expected = only(Said {
        status: Status::NotAssessed,
        detail: "no check",
    });
    let result = found(evidence(Book {
        base_rules: vec![rule("ARC-1")],
        ..book(vec![moved("ARC-1")])
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldSkipRuleWhenItsPhaseIsNotCovered() {
    let expected: Vec<(Status, String)> = Vec::new();
    let result = found(evidence(book(vec![moved("ARC-1")])));
    assert_eq!(result, expected);
}

#[test]
fn shouldEscalateOnceWhenSeveralControlPathsChanged() {
    let expected = only(Said {
        status: Status::Escalate,
        detail: "a.md: bad (and 1 more)",
    });
    let result = found(with_check(Checked {
        id: "CTL-1",
        check: ran(vec![violation("CTL-1"), violation("CTL-1")]),
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldEscalateWhenDeletedRuleIsOutsideThePhase() {
    let expected = only(Said {
        status: Status::Escalate,
        detail: "removed by this change",
    });
    let result = found(evidence(Book {
        base_rules: vec![moved("ARC-1")],
        ..book(Vec::new())
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenNewRuleOfAnotherPhaseIsUnlisted() {
    let expected = only(Said {
        status: Status::NotAssessed,
        detail: "no check",
    });
    let result = found(evidence(Book {
        base_rules: vec![moved("LAY-1")],
        pending: vec![entry(Listed {
            id: "LAY-1",
            until: "2027-03-01",
        })],
        ..book(vec![moved("LAY-1"), moved("ARC-1")])
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenChangeDropsTheEntryOfAnotherPhase() {
    let expected = only(Said {
        status: Status::NotAssessed,
        detail: "no check",
    });
    let result = found(evidence(Book {
        base_rules: vec![moved("ARC-1")],
        base_pending: Some(vec![entry(Listed {
            id: "ARC-1",
            until: "2027-03-01",
        })]),
        ..book(vec![moved("ARC-1")])
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotCountARuleAsPassedWhenItsGroupFoundItBroken() {
    let expected = BTreeSet::from(["DOC-2"]);
    let result = passing(&[Ran {
        rules: &["DOC-1", "DOC-2"],
        outcome: Ok(Report {
            violations: vec![violation("DOC-1")],
            ..Report::default()
        }),
    }]);
    assert_eq!(result, expected);
}
