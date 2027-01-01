use crate::kit::coverage::violation;
use gate::checks::domain::change::Outcome;
use gate::checks::domain::coverage::assess::{Ran, passing};
use gate::checks::domain::coverage::groups::{Proving, proven};
use gate::checks::domain::shared::{ReadError, Report, unreadable};
use std::collections::BTreeSet;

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
