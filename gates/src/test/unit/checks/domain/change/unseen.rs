use crate::kit::fixes::{BUILT, Fixing, UNBUILT, judged};
use crate::kit::proofs::{Citing, change};
use gate::checks::domain::change::{Fix, Rerun, Unfixing, unseen};
use gate::checks::domain::shared::ReadError;

const CODE: &str = "gates/src/main/a.rs";

fn fixed(evidence: &str) -> Vec<String> {
    judged(Fixing {
        evidence,
        path: CODE,
        build: BUILT,
    })
}

fn blocked(why: &str) -> Vec<String> {
    vec![why.to_string()]
}

const UNSEEN: &str = "no cited test fails on the base code by an assertion or a panic in that code";

#[test]
fn shouldPassWhenACitedTestFailsAnAssertionOnTheBase() {
    let expected: Vec<String> = Vec::new();
    let result = fixed("gates/src/test/unit/a.rs shouldAssert");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWhenACitedFileHoldsATestThatFailsAnAssertion() {
    let expected: Vec<String> = Vec::new();
    let result = fixed("gates/src/test/unit/a.rs");
    assert_eq!(result, expected);
}

#[test]
fn shouldBlockWhenTheCitedTestPassesOnTheBase() {
    let expected = blocked(UNSEEN);
    let result = fixed("gates/src/test/unit/a.rs shouldPass");
    assert_eq!(result, expected);
}

#[test]
fn shouldBlockWhenTheCitedTestPanicsWithoutAnAssertion() {
    let expected = blocked(UNSEEN);
    let result = fixed("gates/src/test/unit/a.rs shouldPanic");
    assert_eq!(result, expected);
}

#[test]
fn shouldBlockWhenNoTestIsCited() {
    let expected = blocked(UNSEEN);
    let result = fixed("COST-7");
    assert_eq!(result, expected);
}

#[test]
fn shouldSayTheTestsDoNotBuildWhenTheBaseCodeCannotHoldThem() {
    let expected = blocked(
        "the tests of gates/Cargo.toml do not build on the base code: error \
         (a test can use only what the base already had)",
    );
    let result = judged(Fixing {
        evidence: "gates/src/test/unit/a.rs shouldAssert",
        path: CODE,
        build: UNBUILT,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldRunNothingWhenTheFixTouchesNoProductionCode() {
    let expected: Vec<String> = Vec::new();
    let result = judged(Fixing {
        evidence: "gates/src/test/unit/a.rs shouldPass",
        path: "gates/src/test/unit/a.rs",
        build: UNBUILT,
    });
    assert_eq!(result, expected);
}

fn unasked(_: Fix<'_>) -> Result<Rerun, ReadError> {
    panic!("the tests ran")
}

/// How many violations a change not marked as a fix has.
fn unmarked() -> usize {
    let change = &change(Citing {
        evidence: "gates/src/test/unit/a.rs shouldPass",
        path: CODE,
    });
    let report = unseen(Unfixing {
        change,
        rerun: unasked,
    });
    report.expect("one record").violations.len()
}

#[test]
fn shouldRunNothingWhenTheChangeIsNotMarkedAsAFix() {
    let expected = 0;
    let result = unmarked();
    assert_eq!(result, expected);
}

#[test]
fn shouldRunNothingWhenTheOnlyCodeTouchedIsAResourceOfATest() {
    let expected: Vec<String> = Vec::new();
    let result = judged(Fixing {
        evidence: "gates/src/test/unit/a.rs shouldPass",
        path: "gates/src/test/resources/p/src/main/a.rs",
        build: UNBUILT,
    });
    assert_eq!(result, expected);
}
