use crate::checks::application::run_phase::judged;
use gate::checks::domain::coverage::assess::Status;

#[test]
fn shouldPassUt2WhenFixtureIsUt2Pass() {
    let expected = vec![Status::Pass];
    let result = judged("UT-2.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailUt2WhenFixtureIsUt2Fail() {
    let expected = vec![Status::Fail];
    let result = judged("UT-2.fail");
    assert_eq!(result, expected);
}
