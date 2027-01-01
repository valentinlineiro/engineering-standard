use crate::kit::proofs::{Citing, RECORD, change, cited, coded, judged};
use gate::checks::domain::change::{Outcome, Run};
use gate::checks::domain::shared::{ReadError, unreadable};
use std::collections::BTreeSet;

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

#[test]
fn shouldStandWhenATouchedPathHasASpace() {
    let expected: Vec<String> = Vec::new();
    let result = judged(Citing {
        evidence: "docs/a b.md",
        path: "docs/a b.md",
    });
    assert_eq!(result, expected);
}
