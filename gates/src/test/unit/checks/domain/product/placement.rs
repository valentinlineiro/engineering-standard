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

fn in_production(text: &str) -> Vec<String> {
    misplaced(&[("src/main/a/mod.rs", text)])
}

#[test]
fn shouldReportEveryDisguisedTestWhenItSitsInProductionCode() {
    let disguised = [
        "#[cfg_attr(all(), test)]\nfn a() {}\n",
        "use core::prelude::v1::test as check;\n",
        "/// ```\n/// a();\n/// ```\npub fn a() {}\n",
        "#[bench]\nfn a() {}\n",
        "proptest! {\n    #[test]\n    fn a() {}\n}\n",
        "macro_rules! a {\n    () => {\n        #[test]\n        fn b() {}\n    };\n}\n",
    ];
    let expected = vec![1; 6];
    let result: Vec<usize> = disguised
        .iter()
        .map(|text| in_production(text).len())
        .collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTestsAreOnlyMentioned() {
    let mentioned = "/// ```text\n/// a\n/// ```\n#[cfg_attr(test, derive(Debug))]\npub struct A;\n\
                     pub const B: &str = r\"\n#[test]\n\";\n// #[test]\n";
    let expected: Vec<String> = Vec::new();
    let result = in_production(mentioned);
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
