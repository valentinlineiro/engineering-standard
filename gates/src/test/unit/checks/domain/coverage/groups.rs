use crate::kit::coverage::violation;
use gate::checks::domain::coverage::assess::{Ran, passing};
use gate::checks::domain::shared::Report;
use std::collections::BTreeSet;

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
