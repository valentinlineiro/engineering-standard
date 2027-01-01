use crate::checks::domain::product::product;
use crate::kit::proofs::{Citing, change};
use gate::checks::domain::change::{Fix, Outcome, Rerun, Target};
use gate::checks::domain::coverage::assess::Ran;
use gate::checks::domain::coverage::proving::{Proving, Suite, proven};
use gate::checks::domain::product::Unit;
use gate::checks::domain::shared::{ReadError, unreadable};

fn unasked(_: Fix<'_>) -> Result<Rerun, ReadError> {
    panic!("the tests ran again")
}

fn run(_product: &str) -> Result<Vec<Outcome>, ReadError> {
    panic!("the tests ran")
}

fn broken(product: &str) -> Result<Vec<Outcome>, ReadError> {
    let test = Target {
        product: product.to_string(),
        level: "unit".to_string(),
        name: "a/shouldPass".to_string(),
    };
    Ok(vec![Outcome {
        test,
        passed: false,
        asserted: false,
    }])
}

fn unrunnable(_product: &str) -> Result<Vec<Outcome>, ReadError> {
    Err(unreadable("no test ran"))
}

/// What the first group of a run says, which is TST-11.
fn first(ran: Vec<Ran>) -> Result<Vec<String>, ReadError> {
    let failing = ran.into_iter().next().expect("two rules");
    failing.outcome.map(|report| {
        let found = report.violations.into_iter();
        found
            .map(|violation| format!("{} {}", violation.path, violation.message))
            .collect()
    })
}

fn due<Tests>(tests: Tests) -> Vec<Ran>
where
    Tests: Fn(&str) -> Result<Vec<Outcome>, ReadError>,
{
    proven(Proving {
        due: true,
        change: Err(unreadable("no base given")),
        ran: &[],
        suite: Suite {
            products: Ok(vec!["a/".to_string(), "b/".to_string()]),
            tests,
            rerun: unasked,
            written: Ok(&[]),
        },
    })
}

#[test]
fn shouldRunNoTestWhenThePhaseDoesNotHoldTheRule() {
    let expected = vec![Ok(0), Ok(0), Ok(0)];
    let result: Vec<Result<usize, ReadError>> = proven(Proving {
        due: false,
        change: Err(unreadable("no base given")),
        ran: &[],
        suite: Suite {
            products: Err(unreadable("no file read")),
            tests: run,
            rerun: unasked,
            written: Err(unreadable("no source read")),
        },
    })
    .into_iter()
    .map(|ran| ran.outcome.map(|report| report.violations.len()))
    .collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldNameEachFailedTestWhenEveryProductHasOne() {
    let expected = Ok(vec![
        "a/src/test/unit a/shouldPass failed".to_string(),
        "b/src/test/unit a/shouldPass failed".to_string(),
    ]);
    let result = first(due(broken));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailToAssessWhenTheTestsOfAProductCannotRun() {
    let expected = Err(unreadable("no test ran"));
    let result = first(due(unrunnable));
    assert_eq!(result, expected);
}

fn half(product: &str) -> Result<Vec<Outcome>, ReadError> {
    if product == "a/" {
        return Ok(Vec::new());
    }
    Err(unreadable("no test ran"))
}

/// What LOOP-2 says of a change citing a test of the product that did run.
fn second(ran: Vec<Ran>) -> Result<usize, ReadError> {
    let proof = ran.into_iter().nth(1).expect("two rules");
    proof.outcome.map(|report| report.violations.len())
}

#[test]
fn shouldJudgeTheEvidenceWhenAProductItDoesNotCiteCannotRun() {
    let expected = Ok(1);
    let result = second(proven(Proving {
        due: true,
        change: Ok(change(Citing {
            evidence: "a/src/test/unit/a.rs shouldPass",
            path: "docs/a.md",
        })),
        ran: &[],
        suite: Suite {
            products: Ok(vec!["a/".to_string(), "b/".to_string()]),
            tests: half,
            rerun: unasked,
            written: Ok(&[]),
        },
    }));
    assert_eq!(result, expected);
}

fn judging(written: Result<&[Unit], ReadError>) -> Vec<Ran> {
    proven(Proving {
        due: true,
        change: Err(unreadable("no base given")),
        ran: &[],
        suite: Suite {
            products: Ok(vec![String::new()]),
            tests: broken,
            rerun: unasked,
            written,
        },
    })
}

/// What TST-11 says of a product whose only written test is not the one that ran.
fn unwritten() -> Result<Vec<String>, ReadError> {
    let units = product(&[("src/test/unit/b.rs", "#[test]\nfn shouldAWhenB() {}\n")]);
    first(judging(Ok(&units)))
}

#[test]
fn shouldNameFailedAndUnrunTestsWhenAProductHasBoth() {
    let expected = Ok(vec![
        "src/test/unit a/shouldPass failed".to_string(),
        "src/test/unit/b.rs shouldAWhenB did not run".to_string(),
    ]);
    let result = unwritten();
    assert_eq!(result, expected);
}

#[test]
fn shouldFailToAssessWhenTheSourcesCannotBeRead() {
    let expected = Err(unreadable("no source read"));
    let result = first(judging(Err(unreadable("no source read"))));
    assert_eq!(result, expected);
}
