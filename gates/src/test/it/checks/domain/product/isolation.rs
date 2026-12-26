use crate::checks::application::run_phase::judged;
use gate::checks::domain::coverage::assess::Status;

#[test]
fn shouldPassUt1WhenFixtureIsUt1Pass() {
    let expected = vec![Status::Pass];
    let result = judged("UT-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailUt1WhenFixtureIsUt1Fail() {
    let expected = vec![Status::Fail];
    let result = judged("UT-1.fail");
    assert_eq!(result, expected);
}
