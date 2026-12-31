use super::architecture::read;
use crate::kit::messages;
use gate::checks::domain::product::raising;

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(raising(&read(files)).violations)
}

const ERRORS: &str = "src/main/a/domain/order/errors.rs";
const UNCODED: &str = "pub struct Lost;\npub fn run() -> Result<(), Lost> {\n    Ok(())\n}\n";
const CODED: &str = "pub struct Lost;\nimpl Lost {\n    pub fn code(&self) -> &'static str {\n        \"LOST\"\n    }\n}\npub fn run() -> Result<(), Lost> {\n    Ok(())\n}\n";
const MATCHED: &str = "pub enum Lost {\n    A,\n    B,\n}\nimpl Lost {\n    pub fn code(&self) -> &'static str {\n        match self {\n            Lost::A => \"A\",\n            Lost::B => \"B\",\n        }\n    }\n}\n";
const COMPUTED: &str = "pub struct Lost(String);\nimpl Lost {\n    pub fn code(&self) -> &str {\n        &self.0\n    }\n}\n";
const CURRENCY: &str = "src/main/a/domain/order/money.rs";
const ALIASED: &str = "pub struct Lost;\npub type Result<T> = std::result::Result<T, Lost>;\n";
const FOREIGN: &str =
    "pub struct Error;\npub fn run() -> Result<(), std::fmt::Error> {\n    Ok(())\n}\n";
const TWIN: &str = "src/main/b/domain/order/errors.rs";
const RECEIVED: &str = "pub struct Lost;\nimpl Lost {\n    pub fn code(self: &Self) -> &'static str {\n        (\"LOST\")\n    }\n}\npub fn run() -> Result<(), Lost> {\n    Ok(())\n}\n";

#[test]
fn shouldReportTheErrorWhenItHasNoCode() {
    let expected = vec!["line 2: the error `Lost` has no stable `code`"];
    let result = told(&[(ERRORS, UNCODED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheCodeIsLiteral() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(ERRORS, CODED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenEveryArmOfTheCodeIsLiteral() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(ERRORS, MATCHED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAValueObjectComputesItsCode() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(CURRENCY, COMPUTED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAliasWhenItsErrorHasNoCode() {
    let expected = vec!["line 2: the error `Lost` has no stable `code`"];
    let result = told(&[(ERRORS, ALIASED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheErrorIsFromOutside() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(ERRORS, FOREIGN)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheErrorWhenOnlyItsNamesakeHasACode() {
    let expected = vec!["line 2: the error `Lost` has no stable `code`"];
    let result = told(&[(ERRORS, CODED), (TWIN, UNCODED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheLiteralIsWrapped() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(ERRORS, RECEIVED)]);
    assert_eq!(result, expected);
}
