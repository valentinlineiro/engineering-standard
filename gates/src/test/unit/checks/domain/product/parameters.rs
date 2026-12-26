use crate::kit::parameters::{counted, said};

#[test]
fn shouldReportParameterWhenABooleanIsTakenPlain() {
    let expected = vec![1];
    let result = counted(&["fn held(on: bool) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenABooleanIsBorrowed() {
    let expected = vec![1];
    let result = counted(&["fn held(on: &bool) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenABooleanIsInAConstructor() {
    let expected = vec![1];
    let result = counted(&["struct Held;\nimpl Held {\n    fn new(on: bool) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenABooleanIsInAMacro() {
    let expected = vec![1];
    let result = counted(&["lazy! {\n    fn held(on: bool) {}\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenABooleanIsInAClosure() {
    let expected = vec![1];
    let result = counted(&["fn held() {\n    let kept = |on: bool| on;\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenABooleanIsInATrait() {
    let expected = vec![1];
    let result = counted(&["trait Held {\n    fn set(on: bool);\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenAnOptionIsTaken() {
    let expected = vec![1];
    let result = counted(&["fn held(found: Option<u8>) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenAnOptionIsBorrowed() {
    let expected = vec![1];
    let result = counted(&["fn held(found: &Option<u8>) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenAnOptionIsWrittenInFull() {
    let expected = vec![1];
    let result = counted(&["fn held(found: std::option::Option<u8>) {}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenTheSignatureIsVariadic() {
    let expected = vec![1];
    let result = counted(&["extern \"C\" {\n    fn held(format: u8, ...);\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParameterWhenItIsAnAliasOfATuple() {
    let expected = vec!["is a tuple behind a name".to_string(); 3];
    let result = said(&[
        (
            "src/main/a.rs",
            "fn one(found: Pair) {}\nfn two(found: &Both) {}\nfn three(found: Held<'static>) {}\n",
        ),
        (
            "src/main/b.rs",
            "type Pair = (u8, u8);\nstruct Both(u8, u8);\ntype Held<'held> = (&'held str, u8);\n",
        ),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenAnExternalTraitImposesIt() {
    let expected = vec!["is a boolean parameter".to_string(); 2];
    let result = said(&[
        (
            "src/main/a.rs",
            "impl std::fmt::Display for Held {\n    fn fmt(&self, out: &mut Formatter) {}\n}\n",
        ),
        (
            "src/main/b.rs",
            "trait Show {\n    fn set(on: bool);\n}\nimpl Show for Held {\n    fn set(on: bool) {}\n}\n",
        ),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParameterWhenItsOwnUnitDeclaresThatNameAsAnObject() {
    let expected: Vec<String> = Vec::new();
    let result = said(&[
        (
            "src/main/a.rs",
            "struct Pair {\n    left: u8,\n}\nfn one(found: Pair) {}\n",
        ),
        ("src/main/b.rs", "type Pair = (u8, u8);\n"),
    ]);
    assert_eq!(result, expected);
}
