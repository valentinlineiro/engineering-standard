use crate::kit::messages;
use crate::kit::proofs::{RECORD, passing, record, removed};
use gate::checks::domain::change::{Change, Outcome, Parts, Records, Run};
use gate::checks::domain::shared::{ReadError, unreadable};
use std::collections::BTreeSet;

struct Citing<'held> {
    evidence: &'held str,
    path: &'held str,
}

fn change(citing: Citing<'_>) -> Change {
    let Citing { evidence, path } = citing;
    let paths = [RECORD, "docs/a.md", "docs/gone.md", path];
    Change::new(Parts {
        paths: paths.into_iter().map(str::to_string).collect(),
        records: Records {
            declarations: vec![record(evidence)],
            ..Records::default()
        },
        control: Vec::new(),
        sizes: vec![removed("docs/gone.md")],
    })
}

fn judged(citing: Citing<'_>) -> Vec<String> {
    let report = change(citing).recorded().proven_by(passing());
    messages(report.expect("one record").violations)
}

fn cited(evidence: &str) -> Vec<String> {
    judged(Citing {
        evidence,
        path: "docs/a.md",
    })
}

fn coded(evidence: &str) -> Vec<String> {
    judged(Citing {
        evidence,
        path: "gates/src/main/a.rs",
    })
}

#[test]
fn shouldStandWhenTheCitedTestPassed() {
    let expected: Vec<String> = Vec::new();
    let result = coded("gates/src/test/unit/a.rs shouldPass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCitedTestFailed() {
    let expected = vec!["it works: gates/src/test/unit/a.rs shouldBeBroken did not pass"];
    let result = coded("gates/src/test/unit/a.rs shouldBeBroken");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenNoTestHasTheCitedTitle() {
    let expected = vec!["it works: gates/src/test/unit/a.rs shouldFly did not pass"];
    let result = coded("gates/src/test/unit/a.rs shouldFly");
    assert_eq!(result, expected);
}

#[test]
fn shouldStandWhenEveryTestOfTheCitedFilePassed() {
    let expected: Vec<String> = Vec::new();
    let result = coded("gates/src/test/unit/b.rs");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenATestOfTheCitedFileFailed() {
    let expected = vec!["it works: gates/src/test/unit/a.rs did not pass"];
    let result = coded("gates/src/test/unit/a.rs");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCitedFileHoldsNoTest() {
    let expected = vec!["it works: gates/src/test/unit/c.rs did not pass"];
    let result = coded("gates/src/test/unit/c.rs");
    assert_eq!(result, expected);
}

#[test]
fn shouldStandWhenAnEndToEndFileIsTouched() {
    let expected: Vec<String> = Vec::new();
    let result = judged(Citing {
        evidence: "src/test/e2e/flow.rs",
        path: "src/test/e2e/flow.rs",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldStandWhenTheCitedRulePassed() {
    let expected: Vec<String> = Vec::new();
    let result = coded("COST-7");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCitedRuleDidNotPass() {
    let expected = vec!["it works: COST-9 did not pass"];
    let result = coded("COST-9");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCitedRuleIsOfTheRecordItself() {
    let expected = vec!["it works: LOOP-1 is not evidence"];
    let result = coded("LOOP-1");
    assert_eq!(result, expected);
}

#[test]
fn shouldStandWhenATouchedPathProvesAChangeWithoutCode() {
    let expected: Vec<String> = Vec::new();
    let result = cited("docs/a.md");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenADocumentProvesAChangeOfCode() {
    let expected = vec!["it works: a change under src/ cites a test or a rule, not docs/a.md"];
    let result = judged(Citing {
        evidence: "docs/a.md",
        path: "src/main/a.rs",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCitedPathIsNotTouched() {
    let expected = vec!["it works: docs/b.md does not exist in this change"];
    let result = cited("docs/b.md");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCitedPathIsRemoved() {
    let expected = vec!["it works: docs/gone.md does not exist in this change"];
    let result = cited("docs/gone.md");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheRecordCitesItself() {
    let expected = vec!["it works: changes/95.json is not evidence"];
    let result = cited(RECORD);
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenACriterionNamesNoEvidence() {
    let expected = vec!["it works: names no evidence"];
    let result = cited(" ");
    assert_eq!(result, expected);
}

fn untested(_: &str) -> Result<Vec<Outcome>, ReadError> {
    Err(unreadable("no test ran"))
}

fn unrun(evidence: &str) -> Option<ReadError> {
    let path = "docs/a.md";
    let run = Run {
        tests: untested,
        rules: BTreeSet::new(),
    };
    let change = change(Citing { evidence, path });
    change.recorded().proven_by(run).err()
}

#[test]
fn shouldFailToAssessWhenTheCitedTestsCannotRun() {
    let expected = Some(unreadable("no test ran"));
    let result = unrun("gates/src/test/it/a.rs shouldPass");
    assert_eq!(result, expected);
}
