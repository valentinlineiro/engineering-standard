#[test]
fn shouldReturnTwoWhenAsked() {
    let expected = 3;
    let result = sample::two();
    assert_eq!(result, expected);
}
