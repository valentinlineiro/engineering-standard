use super::architecture::read;
use crate::kit::messages;
use gate::checks::domain::product::raising;

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(raising(&read(files)).violations)
}

const CASE: &str = "src/main/a/application/pay.rs";
const ERRORS: &str = "src/main/a/domain/order/errors.rs";
const OUT: &str = "src/main/a/infrastructure/out/db/db.rs";
const PANICKING: &str = "fn run() {\n    panic!(\"no\");\n}\n";
const UNWRAPPING: &str = "fn run() {\n    go().unwrap();\n}\n";
const TEXTED: &str = "pub fn run() -> Result<(), String> {\n    Ok(())\n}\n";
const BOXED: &str = "pub fn run() -> Result<(), Box<dyn std::error::Error>> {\n    Ok(())\n}\n";
const PRIVATE: &str = "fn run() -> Result<(), String> {\n    Ok(())\n}\n";
const CONTRACT: &str = "pub trait Store {\n    fn put(&self) -> Result<(), &'static str>;\n}\n";
const COMPUTED: &str = "pub struct Lost(String);\nimpl Lost {\n    pub fn code(&self) -> &str {\n        &self.0\n    }\n}\n";
const RENAMED: &str = "pub type Res<T> = Result<T, String>;\n";
const PARSED: &str = "impl FromStr for Order {\n    type Err = String;\n}\n";
const PATHED: &str = "fn run() {\n    std::panic!(\"no\");\n}\n";
const PASSED: &str =
    "fn run(found: Vec<Option<u8>>) {\n    found.into_iter().map(Option::unwrap);\n}\n";
const OWN: &str = "fn run(&self) {\n    self.expect(1);\n}\n";
const DISPLAYED: &str = "pub fn run() -> Result<(), Box<dyn Display>> {\n    Ok(())\n}\n";
const COMMENTED: &str = "pub fn run() -> Result<(), /* why */ String> {\n    Ok(())\n}\n";
const CAUGHT: &str = "pub fn run() -> anyhow::Result<()> {\n    Ok(())\n}\n";

#[test]
fn shouldReportTheCoreWhenItPanics() {
    let expected = vec!["line 2: `panic` raises no typed error"];
    let result = told(&[(CASE, PANICKING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCoreWhenItUnwraps() {
    let expected = vec!["line 2: `unwrap` raises no typed error"];
    let result = told(&[(CASE, UNWRAPPING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheAdapterUnwraps() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(OUT, UNWRAPPING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportThePublicFunctionWhenItsErrorIsText() {
    let expected = vec!["line 1: the error type `String` is untyped"];
    let result = told(&[(CASE, TEXTED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportThePublicFunctionWhenItsErrorIsBoxed() {
    let expected = vec!["line 1: the error type `Box<dyn std::error::Error>` is untyped"];
    let result = told(&[(CASE, BOXED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheFunctionIsPrivate() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(CASE, PRIVATE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheContractWhenItsErrorIsText() {
    let expected = vec!["line 2: the error type `&'static str` is untyped"];
    let result = told(&[(CASE, CONTRACT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCodeWhenItIsNotLiteral() {
    let expected = vec!["line 3: the `code` of `Lost` is not a literal"];
    let result = told(&[(ERRORS, COMPUTED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCoreWhenItRaisesACatchAll() {
    let expected = vec!["line 1: `anyhow::Result` is a catch-all error"];
    let result = told(&[(CASE, CAUGHT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAliasWhenItsErrorIsText() {
    let expected = vec!["line 1: the error type `String` is untyped"];
    let result = told(&[(CASE, RENAMED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAssociatedErrorWhenItIsText() {
    let expected = vec!["line 2: the error type `String` is untyped"];
    let result = told(&[(ERRORS, PARSED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCoreWhenItPanicsByPath() {
    let expected = vec!["line 2: `panic` raises no typed error"];
    let result = told(&[(CASE, PATHED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCoreWhenItPassesUnwrap() {
    let expected = vec!["line 2: `unwrap` raises no typed error"];
    let result = told(&[(CASE, PASSED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheTypeHasItsOwnExpect() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(CASE, OWN)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportThePublicFunctionWhenItsErrorIsAnyTraitObject() {
    let expected = vec!["line 1: the error type `Box<dyn Display>` is untyped"];
    let result = told(&[(CASE, DISPLAYED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheTextWhenACommentPrecedesIt() {
    let expected = vec!["line 1: the error type `String` is untyped"];
    let result = told(&[(CASE, COMMENTED)]);
    assert_eq!(result, expected);
}
