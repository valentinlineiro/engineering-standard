use gate::checks::domain::change::{Outcome, Target};
use gate::checks::domain::coverage::assess::Ran;
use gate::checks::domain::coverage::proving::{Proving, Suite, proven};
use gate::checks::domain::shared::{ReadError, unreadable};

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
        },
    })
}

#[test]
fn shouldRunNoTestWhenThePhaseDoesNotHoldTheRule() {
    let expected = vec![Ok(0), Ok(0)];
    let result: Vec<Result<usize, ReadError>> = proven(Proving {
        due: false,
        change: Err(unreadable("no base given")),
        ran: &[],
        suite: Suite {
            products: Err(unreadable("no file read")),
            tests: run,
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
