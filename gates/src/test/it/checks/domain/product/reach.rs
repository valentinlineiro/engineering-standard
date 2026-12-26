use crate::checks::application::run_phase::judged;
use gate::checks::domain::coverage::assess::Status;

#[test]
fn shouldPassUt3WhenFixtureIsUt3Pass() {
    let expected = vec![Status::Pass];
    let result = judged("UT-3.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailUt3WhenFixtureIsUt3Fail() {
    let expected = vec![Status::Fail];
    let result = judged("UT-3.fail");
    assert_eq!(result, expected);
}
