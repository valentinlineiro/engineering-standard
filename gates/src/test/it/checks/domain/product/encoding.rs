use crate::checks::application::run_phase::judged;
use gate::checks::domain::coverage::assess::Status;

#[test]
fn shouldPassName3WhenFixtureIsName3Pass() {
    let expected = vec![Status::Pass];
    let result = judged("NAME-3.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailName3WhenFixtureIsName3Fail() {
    let expected = vec![Status::Fail];
    let result = judged("NAME-3.fail");
    assert_eq!(result, expected);
}
