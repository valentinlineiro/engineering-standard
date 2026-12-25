use super::{CODE, TEST, paths, product};
use gate::checks::domain::product::placement;

fn misplaced(files: &[(&str, &str)]) -> Vec<String> {
    paths(placement(&product(files)))
}

#[test]
fn shouldReportNothingWhenTheTestMirrorsItsModule() {
    let expected: Vec<String> = Vec::new();
    let result = misplaced(&[
        ("src/main/a/mod.rs", CODE),
        ("src/test/unit/a/mod.rs", TEST),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenItSitsInProductionCode() {
    let expected = vec!["src/main/a/mod.rs".to_string()];
    let inline = "#[cfg(test)]\nmod tests {\n    #[test]\n    fn shouldAWhenB() {}\n}\n";
    let result = misplaced(&[("src/main/a/mod.rs", inline)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenItSitsInTheCargoTestFolder() {
    let expected = vec!["tests/a.rs".to_string()];
    let result = misplaced(&[("tests/a.rs", "#[tokio::test(flavor = \"x\")]\n")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenItSitsInTheKit() {
    let expected = vec!["src/test/kit/mod.rs".to_string()];
    let result = misplaced(&[("src/test/kit/mod.rs", TEST)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFileWhenItHoldsOnlyHelpersUnderALevel() {
    let expected = vec!["src/test/unit/a/mod.rs".to_string()];
    let result = misplaced(&[("src/test/unit/a/mod.rs", CODE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenItMirrorsNoModule() {
    let expected = vec!["src/test/it/b.rs".to_string()];
    let result = misplaced(&[("src/main/a.rs", CODE), ("src/test/it/b.rs", TEST)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheTestIsAContractSuite() {
    let expected: Vec<String> = Vec::new();
    let result = misplaced(&[("src/test/it/contract/b.rs", TEST)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTitleWhenItRepeatsAtAnotherLevel() {
    let expected = vec!["src/test/unit/a.rs".to_string()];
    let result = misplaced(&[
        ("src/main/a.rs", CODE),
        ("src/test/it/a.rs", TEST),
        ("src/test/unit/a.rs", TEST),
    ]);
    assert_eq!(result, expected);
}
