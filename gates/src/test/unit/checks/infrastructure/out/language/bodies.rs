use crate::kit::bodies::{body, shaped};

#[test]
fn shouldAcceptBodyWhenResultIsACall() {
    let expected = vec![true];
    let result = shaped("found(\"a\")");
    assert_eq!(result, expected);
}

#[test]
fn shouldAcceptBodyWhenOutcomeOfACallIsRead() {
    let expected = vec![true];
    let result = shaped("&run(1).map(|held| { let size = held; size })?.await[0].len as u8");
    assert_eq!(result, expected);
}

#[test]
fn shouldAcceptBodyWhenCallIsOnAUnitStruct() {
    let expected = vec![true];
    let result = shaped("Run.set()");
    assert_eq!(result, expected);
}

#[test]
fn shouldAcceptBodyWhenCallIsOnAStructLiteral() {
    let expected = vec![true];
    let result = shaped("!Held { size: 1 }.full()");
    assert_eq!(result, expected);
}

#[test]
fn shouldRejectBodyWhenResultIsAList() {
    let expected = vec![false];
    let result = shaped("[1].map(found)");
    assert_eq!(result, expected);
}

#[test]
fn shouldRejectBodyWhenResultIsATuple() {
    let expected = vec![false];
    let result = shaped("(found(1), found(2))");
    assert_eq!(result, expected);
}

#[test]
fn shouldRejectBodyWhenResultIsAMacro() {
    let expected = vec![false];
    let result = shaped("vec![found(1)]");
    assert_eq!(result, expected);
}

#[test]
fn shouldRejectBodyWhenResultIsOverAConstant() {
    let expected = vec![false];
    let result = shaped("CASES.iter().map(found)");
    assert_eq!(result, expected);
}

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
