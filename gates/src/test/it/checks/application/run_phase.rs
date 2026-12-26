use crate::changes::UnreadableChanges;
use crate::clock::FixedClock;
use crate::rulebook::HookRulebook;
use gate::checks::application::rulebook::Asked;
use gate::checks::application::run_phase::{Code, RunPhase, Sources};
use gate::checks::domain::coverage::assess::Status;
use gate::checks::infrastructure::out::language::Rust;
use gate::checks::infrastructure::out::persistence::GitRepository;
use std::path::Path;

/// What the run says of the rule a fixture is named after.
fn judged(fixture: &str) -> Vec<Status> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let root = root.join(fixture);
    let rule = fixture.split('.').next().unwrap_or_default();
    let sources = Sources {
        code: Code {
            repository: Box::new(GitRepository::new(root.clone())),
            language: Box::new(Rust::new(root)),
        },
        changes: Box::new(UnreadableChanges),
        rulebook: Box::new(HookRulebook(rule.to_string())),
        clock: Box::new(FixedClock),
    };
    let asked = Asked {
        phase: "hook".to_string(),
        base: None,
    };
    let lines = RunPhase::new(sources).run(&asked).expect("run");
    lines.into_iter().map(|line| line.status).collect()
}

#[test]
fn shouldPassLay1WhenFixtureIsLay1Pass() {
    let expected = vec![Status::Pass];
    let result = judged("LAY-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailLay1WhenFixtureIsLay1Fail() {
    let expected = vec![Status::Fail];
    let result = judged("LAY-1.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTst2WhenFixtureIsTst2Pass() {
    let expected = vec![Status::Pass];
    let result = judged("TST-2.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailTst2WhenFixtureIsTst2Fail() {
    let expected = vec![Status::Fail];
    let result = judged("TST-2.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassFmt1WhenFixtureIsFmt1Pass() {
    let expected = vec![Status::Pass];
    let result = judged("FMT-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailFmt1WhenFixtureIsFmt1Fail() {
    let expected = vec![Status::Fail];
    let result = judged("FMT-1.fail");
    assert_eq!(result, expected);
}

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
