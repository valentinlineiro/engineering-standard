use crate::kit::bodies::judged;

#[test]
fn shouldReportTestWhenItsBodyHasAnotherShape() {
    let expected = vec!["`shouldAWhenB` is not expected, result and one equality".to_string()];
    let result = judged("src/test/unit/a.rs");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTestWhenItIsNotAUnitTest() {
    let expected: Vec<String> = Vec::new();
    let result = judged("src/test/it/a.rs");
    assert_eq!(result, expected);
}
