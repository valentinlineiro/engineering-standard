use crate::kit::proofs::coded;

#[test]
fn shouldStandWhenTheCitedTestPassed() {
    let expected: Vec<String> = Vec::new();
    let result = coded("gates/src/test/unit/a.rs shouldPass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCitedTestFailed() {
    let expected = vec!["it works: gates/src/test/unit/a.rs shouldBeBroken did not pass"];
    let result = coded("gates/src/test/unit/a.rs shouldBeBroken");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenNoTestHasTheCitedTitle() {
    let expected = vec!["it works: gates/src/test/unit/a.rs shouldFly did not pass"];
    let result = coded("gates/src/test/unit/a.rs shouldFly");
    assert_eq!(result, expected);
}

#[test]
fn shouldStandWhenEveryTestOfTheCitedFilePassed() {
    let expected: Vec<String> = Vec::new();
    let result = coded("gates/src/test/unit/b.rs");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenATestOfTheCitedFileFailed() {
    let expected = vec!["it works: gates/src/test/unit/a.rs did not pass"];
    let result = coded("gates/src/test/unit/a.rs");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCitedFileHoldsNoTest() {
    let expected = vec!["it works: gates/src/test/unit/c.rs did not pass"];
    let result = coded("gates/src/test/unit/c.rs");
    assert_eq!(result, expected);
}

#[test]
fn shouldStandWhenEveryCaseOfTheCitedTestPassed() {
    let expected: Vec<String> = Vec::new();
    let result = coded("gates/src/test/unit/d.rs shouldPassEach");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenACaseOfTheCitedTestFailed() {
    let expected = vec!["it works: gates/src/test/unit/d.rs shouldFailOne did not pass"];
    let result = coded("gates/src/test/unit/d.rs shouldFailOne");
    assert_eq!(result, expected);
}

#[test]
fn shouldStandWhenTheCitedTitleNamesAnInnerModule() {
    let expected: Vec<String> = Vec::new();
    let result = coded("gates/src/test/unit/d.rs cases::shouldPass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCitedTestIsOfAnotherLevel() {
    let expected = vec!["it works: gates/src/test/it/a.rs shouldPass did not pass"];
    let result = coded("gates/src/test/it/a.rs shouldPass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheCitedTestIsOfAnotherProduct() {
    let expected = vec!["it works: web/src/test/unit/a.rs shouldPass did not pass"];
    let result = coded("web/src/test/unit/a.rs shouldPass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheRootOfALevelHoldsAFailedTest() {
    let expected = vec!["it works: gates/src/test/unit/main.rs did not pass"];
    let result = coded("gates/src/test/unit/main.rs");
    assert_eq!(result, expected);
}
