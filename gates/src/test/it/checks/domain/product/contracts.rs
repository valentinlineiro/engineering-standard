use crate::checks::application::run_phase::judged;
use gate::checks::domain::coverage::assess::Status;

#[test]
fn shouldPassLay2WhenFixtureIsLay2Pass() {
    let expected = vec![Status::Pass];
    let result = judged("LAY-2.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailLay2WhenFixtureIsLay2Fail() {
    let expected = vec![Status::Fail];
    let result = judged("LAY-2.fail");
    assert_eq!(result, expected);
}
