use crate::kit::bodies::body;

#[test]
fn shouldRejectBodyWhenItHasAnotherStatement() {
    let expected = vec![false];
    let result = body(
        "let size = 1;\nlet expected = 1;\nlet result = found(size);\nassert_eq!(result, expected);",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldRejectBodyWhenResultComesFirst() {
    let expected = vec![false];
    let result = body("let result = found();\nlet expected = 1;\nassert_eq!(result, expected);");
    assert_eq!(result, expected);
}

#[test]
fn shouldRejectBodyWhenTheAssertionIsNotAnEquality() {
    let expected = vec![false];
    let result = body("let expected = 1;\nlet result = found();\nassert_ne!(result, expected);");
    assert_eq!(result, expected);
}

#[test]
fn shouldRejectBodyWhenTheAssertionCarriesAThirdArgument() {
    let expected = vec![false];
    let result =
        body("let expected = 1;\nlet result = found();\nassert_eq!(result, expected, \"a\");");
    assert_eq!(result, expected);
}

#[test]
fn shouldRejectBodyWhenTheEqualityIsOfSomethingElse() {
    let expected = vec![false];
    let result = body("let expected = 1;\nlet result = found();\nassert_eq!(result, 1);");
    assert_eq!(result, expected);
}

#[test]
fn shouldAcceptBodyWhenItHoldsCommentsAndReversedOperands() {
    let expected = vec![true];
    let result =
        body("// why\nlet expected = 1;\nlet mut result = found();\nassert_eq!(expected, result,)");
    assert_eq!(result, expected);
}
