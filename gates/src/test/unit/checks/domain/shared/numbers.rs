use gate::checks::domain::shared::written_number;

#[test]
fn shouldReadTheNumberWhenTheTextIsAllDigits() {
    let expected = Some(207);
    let result = written_number("207");
    assert_eq!(result, expected);
}

#[test]
fn shouldReadNoNumberWhenTheTextIsEmpty() {
    let expected = None;
    let result = written_number("");
    assert_eq!(result, expected);
}

#[test]
fn shouldReadNoNumberWhenTheTextHasASign() {
    let expected = None;
    let result = written_number("+2");
    assert_eq!(result, expected);
}

#[test]
fn shouldReadNoNumberWhenTheDigitsDoNotFit() {
    let expected = None;
    let result = written_number("18446744073709551616");
    assert_eq!(result, expected);
}
