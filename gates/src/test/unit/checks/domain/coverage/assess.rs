use crate::kit::coverage::{
    book, entry, evidence, found, moved, only, ran, rule, unreadable, violation,
};
use gate::checks::domain::coverage::Book;
use gate::checks::domain::coverage::assess::{Evidence, Ran, Status};

fn with_check(check: (&str, Ran)) -> Evidence {
    Evidence {
        ran: vec![check.1],
        ..evidence(book(vec![rule(check.0)]))
    }
}

fn listed(until: &str) -> Evidence {
    evidence(Book {
        pending: vec![entry(("ARC-1", until))],
        ..book(vec![rule("ARC-1")])
    })
}

#[test]
fn shouldEscalateWhenRuleIsDeletedByTheChange() {
    let expected = only((Status::Escalate, "removed by this change"));
    let result = found(evidence(Book {
        base_rules: vec![rule("ARC-1")],
        ..book(Vec::new())
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenCheckedRuleIsViolated() {
    let expected = only((Status::Fail, "a.md: bad"));
    let result = found(with_check(("DOC-1", ran(vec![violation("DOC-1")]))));
    assert_eq!(result, expected);
}

#[test]
fn shouldEscalateWhenControlPathChanged() {
    let expected = only((Status::Escalate, "a.md: bad"));
    let result = found(with_check(("CTL-1", ran(vec![violation("CTL-1")]))));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenCheckCouldNotRun() {
    let expected = only((Status::NotAssessed, "boom"));
    let result = found(with_check(("DOC-1", unreadable())));
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWhenCheckedRuleIsClean() {
    let expected = only((Status::Pass, ""));
    let result = found(with_check(("DOC-1", ran(Vec::new()))));
    assert_eq!(result, expected);
}

#[test]
fn shouldStayPendingWhenDateIsToday() {
    let expected = only((Status::Pending, "until 2027-01-01"));
    let result = found(listed("2027-01-01"));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenPendingDateHasPassed() {
    let expected = only((Status::Fail, "pending date passed"));
    let result = found(listed("2026-12-31"));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenRuleIsNeitherCheckedNorListed() {
    let expected = only((Status::NotAssessed, "no check"));
    let result = found(evidence(book(vec![rule("ARC-1")])));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportRuleWhenChangeMovesItToNightly() {
    let expected = only((Status::NotAssessed, "no check"));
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
    let expected = only((Status::Escalate, "a.md: bad (and 1 more)"));
    let broken = vec![violation("CTL-1"), violation("CTL-1")];
    let result = found(with_check(("CTL-1", ran(broken))));
    assert_eq!(result, expected);
}

#[test]
fn shouldEscalateWhenDeletedRuleIsOutsideThePhase() {
    let expected = only((Status::Escalate, "removed by this change"));
    let result = found(evidence(Book {
        base_rules: vec![moved("ARC-1")],
        ..book(Vec::new())
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenNewRuleOfAnotherPhaseIsUnlisted() {
    let expected = only((Status::NotAssessed, "no check"));
    let result = found(evidence(Book {
        base_rules: vec![moved("LAY-1")],
        pending: vec![entry(("LAY-1", "2027-03-01"))],
        ..book(vec![moved("LAY-1"), moved("ARC-1")])
    }));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenChangeDropsTheEntryOfAnotherPhase() {
    let expected = only((Status::NotAssessed, "no check"));
    let result = found(evidence(Book {
        base_rules: vec![moved("ARC-1")],
        base_pending: Some(vec![entry(("ARC-1", "2027-03-01"))]),
        ..book(vec![moved("ARC-1")])
    }));
    assert_eq!(result, expected);
}
