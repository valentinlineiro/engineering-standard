use gate::checks::domain::change::Outcome;
use gate::checks::domain::coverage::groups::{Proving, proven};
use gate::checks::domain::shared::{ReadError, unreadable};

fn run(_product: &str) -> Result<Vec<Outcome>, ReadError> {
    panic!("the tests ran")
}

#[test]
fn shouldRunNoTestWhenThePhaseDoesNotHoldTheRule() {
    let expected = vec![Ok(0)];
    let result: Vec<Result<usize, ReadError>> = proven(Proving {
        due: false,
        change: Err(unreadable("no base given")),
        ran: &[],
        tests: run,
    })
    .into_iter()
    .map(|ran| ran.outcome.map(|report| report.violations.len()))
    .collect();
    assert_eq!(result, expected);
}
