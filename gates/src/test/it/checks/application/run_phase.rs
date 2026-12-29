use crate::fixtures::misjudged;

#[test]
fn shouldMisjudgeNothingWhenEveryCheckedRuleHasFixtures() {
    let expected: Vec<String> = Vec::new();
    let result = misjudged();
    assert_eq!(result, expected);
}
