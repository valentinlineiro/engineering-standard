use std::fs;

#[test]
fn shouldAWhenB() {
    let expected = 1;
    let result = one();
    assert_eq!(result, expected);
}
