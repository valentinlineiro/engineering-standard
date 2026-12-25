use super::{paths, product};
use gate::checks::domain::product::titles;

/// Whether a test with this title is reported.
fn is_reported(title: &str) -> bool {
    let text = format!("#[test]\nfn {title}() {{}}\n");
    let units = product(&[("src/test/unit/a.rs", &text)]);
    !paths(titles(&units)).is_empty()
}

fn all(asked: &[&str]) -> Vec<bool> {
    asked.iter().map(|title| is_reported(title)).collect()
}

#[test]
fn shouldPassTitleWhenItIsShouldXWhenY() {
    let expected = vec![false; 3];
    let result = all(&[
        "shouldAWhenB",
        "shouldFailSec14WhenFixtureIsSec14Fail",
        "shouldAskWhenToStopWhenToldWhen_1",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTitleWhenItIsNotShouldXWhenY() {
    let expected = vec![true; 6];
    let result = all(&[
        "should_fail_when_empty",
        "shouldFail",
        "shouldWhenEmpty",
        "shouldfailWhenEmpty",
        "shouldFailWhenempty",
        "itShouldFailWhenEmpty",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTestWhenItHasNoName() {
    let expected: Vec<String> = Vec::new();
    let units = product(&[("src/test/fuzz/a.rs", "fuzz_target!(|bytes: &[u8]| {});\n")]);
    let result = paths(titles(&units));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTitleWhenACaseNamesItWrong() {
    let written = [
        "#[rstest]\n#[case::snake_name(1)]\nfn shouldAWhenB(held: u8) {}\n",
        "#[test_case(1 ; \"plain words\")]\nfn shouldAWhenB(held: u8) {}\n",
    ];
    let expected = vec![1, 1];
    let result: Vec<usize> = written
        .iter()
        .map(|text| {
            let units = product(&[("src/test/unit/a.rs", text)]);
            paths(titles(&units)).len()
        })
        .collect();
    assert_eq!(result, expected);
}
