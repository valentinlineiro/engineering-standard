use super::run_phase::judged;
use gate::checks::domain::coverage::assess::Status;

#[test]
fn shouldPassName1WhenFixtureIsName1Pass() {
    let expected = vec![Status::Pass];
    let result = judged("NAME-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailName1WhenFixtureIsName1Fail() {
    let expected = vec![Status::Fail];
    let result = judged("NAME-1.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassName2WhenFixtureIsName2Pass() {
    let expected = vec![Status::Pass];
    let result = judged("NAME-2.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailName2WhenFixtureIsName2Fail() {
    let expected = vec![Status::Fail];
    let result = judged("NAME-2.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassName4WhenFixtureIsName4Pass() {
    let expected = vec![Status::Pass];
    let result = judged("NAME-4.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailName4WhenFixtureIsName4Fail() {
    let expected = vec![Status::Fail];
    let result = judged("NAME-4.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassSup1WhenFixtureIsSup1Pass() {
    let expected = vec![Status::Pass];
    let result = judged("SUP-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailSup1WhenFixtureIsSup1Fail() {
    let expected = vec![Status::Fail];
    let result = judged("SUP-1.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTst8WhenFixtureIsTst8Pass() {
    let expected = vec![Status::Pass];
    let result = judged("TST-8.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailTst8WhenFixtureIsTst8Fail() {
    let expected = vec![Status::Fail];
    let result = judged("TST-8.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassMag1WhenFixtureIsMag1Pass() {
    let expected = vec![Status::Pass];
    let result = judged("MAG-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailMag1WhenFixtureIsMag1Fail() {
    let expected = vec![Status::Fail];
    let result = judged("MAG-1.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTst3WhenFixtureIsTst3Pass() {
    let expected = vec![Status::Pass];
    let result = judged("TST-3.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailTst3WhenFixtureIsTst3Fail() {
    let expected = vec![Status::Fail];
    let result = judged("TST-3.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCls1WhenFixtureIsCls1Pass() {
    let expected = vec![Status::Pass];
    let result = judged("CLS-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailCls1WhenFixtureIsCls1Fail() {
    let expected = vec![Status::Fail];
    let result = judged("CLS-1.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassInt1WhenFixtureIsInt1Pass() {
    let expected = vec![Status::Pass];
    let result = judged("INT-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailInt1WhenFixtureIsInt1Fail() {
    let expected = vec![Status::Fail];
    let result = judged("INT-1.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassPar1WhenFixtureIsPar1Pass() {
    let expected = vec![Status::Pass];
    let result = judged("PAR-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailPar1WhenFixtureIsPar1Fail() {
    let expected = vec![Status::Fail];
    let result = judged("PAR-1.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassUt4WhenFixtureIsUt4Pass() {
    let expected = vec![Status::Pass];
    let result = judged("UT-4.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailUt4WhenFixtureIsUt4Fail() {
    let expected = vec![Status::Fail];
    let result = judged("UT-4.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCc1WhenFixtureIsCc1Pass() {
    let expected = vec![Status::Pass];
    let result = judged("CC-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailCc1WhenFixtureIsCc1Fail() {
    let expected = vec![Status::Fail];
    let result = judged("CC-1.fail");
    assert_eq!(result, expected);
}
