#[test]
fn shouldReturnTwoWhenAsked() {
    let expected = 2;
    let result = sample::two();
    assert_eq!(result, expected);
}
