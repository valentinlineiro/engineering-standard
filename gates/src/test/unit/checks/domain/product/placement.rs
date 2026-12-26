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
    let result = misplaced(&[(
        "src/main/a/mod.rs",
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn shouldAWhenB() {}\n}\n",
    )]);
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

fn in_production(text: &str) -> Vec<String> {
    misplaced(&[("src/main/a/mod.rs", text)])
}

#[test]
fn shouldReportDisguisedTestWhenItIsAddedByCondition() {
    let expected = 1;
    let result = in_production("#[cfg_attr(all(), test)]\nfn a() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportDisguisedTestWhenItsAttributeIsRenamed() {
    let expected = 1;
    let result = in_production("use core::prelude::v1::test as check;\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportDisguisedTestWhenItIsADocumentationExample() {
    let expected = 1;
    let result = in_production("/// ```\n/// a();\n/// ```\npub fn a() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportDisguisedTestWhenItIsABenchmark() {
    let expected = 1;
    let result = in_production("#[bench]\nfn a() {}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportDisguisedTestWhenAMacroDeclaresProperties() {
    let expected = 1;
    let result = in_production("proptest! {\n    #[test]\n    fn a() {}\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportDisguisedTestWhenAMacroRuleDeclaresIt() {
    let expected = 1;
    let result = in_production(
        "macro_rules! a {\n    () => {\n        #[test]\n        fn b() {}\n    };\n}\n",
    )
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTestsAreOnlyMentioned() {
    let expected: Vec<String> = Vec::new();
    let result = in_production(
        "/// ```text\n/// a\n/// ```\n#[cfg_attr(test, derive(Debug))]\npub struct A;\n\
                     pub const B: &str = r\"\n#[test]\n\";\n// #[test]\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportHelperWhenACommentPosesAsItsTest() {
    let expected = vec!["src/test/unit/a/mod.rs".to_string()];
    let result = misplaced(&[("src/test/unit/a/mod.rs", "/*\n#[test]\n*/\npub fn b() {}\n")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheTestIsAFuzzTarget() {
    let expected: Vec<String> = Vec::new();
    let result = misplaced(&[
        ("src/main/a.rs", CODE),
        ("src/test/fuzz/a.rs", "fuzz_target!(|bytes: &[u8]| {});\n"),
    ]);
    assert_eq!(result, expected);
}
