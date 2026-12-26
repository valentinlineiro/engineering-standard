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
    let result = paths(titles(&product(&[(
        "src/test/fuzz/a.rs",
        "fuzz_target!(|bytes: &[u8]| {});\n",
    )])));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTitleWhenACaseIsNamedInSnakeCase() {
    let expected = 1;
    let result = paths(titles(&product(&[(
        "src/test/unit/a.rs",
        "#[rstest]\n#[case::snake_name(1)]\nfn shouldAWhenB(held: u8) {}\n",
    )])))
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTitleWhenACaseIsDescribedInWords() {
    let expected = 1;
    let result = paths(titles(&product(&[(
        "src/test/unit/a.rs",
        "#[test_case(1 ; \"plain words\")]\nfn shouldAWhenB(held: u8) {}\n",
    )])))
    .len();
    assert_eq!(result, expected);
}
