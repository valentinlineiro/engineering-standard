use crate::kit::messages;
use gate::checks::domain::change::{Amended, Change, Claims, Declaration, Parts, Records};

const RECORD: &str = "changes/63.json";

fn record() -> Declaration {
    Declaration {
        path: RECORD.to_string(),
        faults: Vec::new(),
        claims: Claims {
            defect: false,
            scope: vec!["gates/".to_string(), "pending-rules".to_string()],
            decision: false,
            done: Vec::new(),
        },
    }
}

fn faulty() -> Declaration {
    Declaration {
        faults: vec!["no asked".to_string()],
        ..record()
    }
}

fn decided() -> Declaration {
    let mut found = record();
    found.claims.decision = true;
    found
}

struct Touching {
    path: &'static str,
    declarations: Vec<Declaration>,
}

fn change(touching: Touching) -> Change {
    let Touching { path, declarations } = touching;
    Change::new(Parts {
        paths: vec![RECORD.to_string(), path.to_string()],
        records: Records {
            declarations,
            ..Records::default()
        },
        control: vec!["gates/".to_string()],
        sizes: Vec::new(),
    })
}

fn declared(declarations: Vec<Declaration>) -> Vec<String> {
    let path = "docs/a.md";
    let change = change(Touching { path, declarations });
    messages(change.recorded().form().violations)
}

fn escalated(declarations: Vec<Declaration>) -> Vec<String> {
    let path = "gates/a.rs";
    let change = change(Touching { path, declarations });
    messages(change.recorded().form().violations)
}

fn strays(path: &'static str) -> Vec<String> {
    let declarations = vec![record()];
    let report = change(Touching { path, declarations }).recorded().scope();
    let violations = report.expect("a record states a scope").violations;
    violations.into_iter().map(|found| found.path).collect()
}

#[test]
fn shouldReportNothingWhenTheRecordIsWhole() {
    let expected: Vec<String> = Vec::new();
    let result = declared(vec![record()]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheRecordWhenThereIsNone() {
    let expected = vec!["no change record"];
    let result = declared(Vec::new());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheRecordsWhenThereAreTwo() {
    let expected = vec!["2 change records, not one"];
    let result = declared(vec![record(), record()]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEachFaultWhenTheRecordLacksAField() {
    let expected = vec!["no asked"];
    let result = declared(vec![faulty()]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheDecisionWhenAnEscalatedChangeNamesNone() {
    let expected = vec!["escalated, and no record names the decision"];
    let result = escalated(vec![record()]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAnEscalatedChangeNamesItsDecision() {
    let expected: Vec<String> = Vec::new();
    let result = escalated(vec![decided()]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheFileWhenItIsOutsideTheScope() {
    let expected = vec!["docs/a.md"];
    let result = strays("docs/a.md");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheFileIsUnderTheScope() {
    let expected: Vec<String> = Vec::new();
    let result = strays("gates/src/a.rs");
    assert_eq!(result, expected);
}

fn is_scope_unassessed(declarations: Vec<Declaration>) -> bool {
    let path = "docs/a.md";
    let change = change(Touching { path, declarations });
    change.recorded().scope().is_err()
}

#[test]
fn shouldNotAssessTheScopeWhenThereIsNoRecord() {
    let expected = true;
    let result = is_scope_unassessed(Vec::new());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportAnotherRecordWhenItIsOutsideTheScope() {
    let expected = vec!["changes/0.json"];
    let result = strays("changes/0.json");
    assert_eq!(result, expected);
}

fn amended() -> Amended {
    Amended {
        path: "changes/0.json".to_string(),
        kept: true,
    }
}

fn amending(amended: Amended) -> Vec<String> {
    let change = Change::new(Parts {
        paths: Vec::new(),
        records: Records {
            declarations: vec![decided()],
            amended: vec![amended],
            ..Records::default()
        },
        control: Vec::new(),
        sizes: Vec::new(),
    });
    let violations = change.recorded().form().violations.into_iter();
    violations.map(|found| found.subject).collect()
}

#[test]
fn shouldNameTheRecordAsSubjectWhenItKeepsItsProof() {
    let expected = vec!["changes/0.json"];
    let result = amending(amended());
    assert_eq!(result, expected);
}

#[test]
fn shouldNameNoSubjectWhenTheRecordLosesItsProof() {
    let expected = vec![""];
    let result = amending(Amended {
        kept: false,
        ..amended()
    });
    assert_eq!(result, expected);
}
