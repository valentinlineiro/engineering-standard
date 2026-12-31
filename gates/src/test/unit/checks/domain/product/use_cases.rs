use super::product;
use crate::kit::messages;
use gate::checks::domain::product::use_cases;

const PATH: &str = "src/main/a/application/pay.rs";
const BUILT: &str = "pub struct Pay;\nimpl Pay {\n    pub fn new() -> Self {\n        Pay\n    }\n    pub fn run(&self) {}\n}\n";
const TWICE: &str = "pub fn pay() {}\npub fn refund() {}\n";
const CLOSED: &str = "fn pay() {}\n";
const CALLING: &str = "use super::refund::refund;\npub fn pay() {\n    refund();\n}\n";
const REACHING: &str = "pub fn pay() {\n    crate::a::application::refund::refund();\n}\n";
const OTHER: (&str, &str) = ("src/main/a/application/refund.rs", "pub fn refund() {}\n");
const PORT: (&str, &str) = (
    "src/main/a/application/port.rs",
    "pub trait Port {\n    fn get(&self);\n    fn put(&self);\n}\n",
);
const PORTED: &str = "use super::port::Port;\npub fn pay() {}\n";
const MANAGING: &str = "pub struct PaymentManager;\npub fn pay() {}\n";
const SERVING: &str = "struct PaymentService;\npub fn pay() {}\n";
const MESSAGING: &str = "struct Messaging;\npub fn pay() {}\n";

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(use_cases(&product(files)).violations)
}

#[test]
fn shouldReportNothingWhenTheOnlyEntryIsBesideAConstructor() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(PATH, BUILT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheUnitWhenItHasTwoEntries() {
    let expected = vec!["a use case with 2 public entry points"];
    let result = told(&[(PATH, TWICE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheUnitWhenItHasNoEntry() {
    let expected = vec!["a use case with 0 public entry points"];
    let result = told(&[(PATH, CLOSED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheUseCaseWhenItImportsAnother() {
    let expected = vec!["depends on the use case `refund`"];
    let result = told(&[(PATH, CALLING), OTHER]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheUseCaseWhenItReachesAnotherByItsPath() {
    let expected = vec!["depends on the use case `refund`"];
    let result = told(&[(PATH, REACHING), OTHER]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenItImportsAContract() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(PATH, PORTED), PORT]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheNameWhenItSaysManager() {
    let expected = vec!["`PaymentManager` names no purpose"];
    let result = told(&[(PATH, MANAGING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheNameWhenItIsAService() {
    let expected = vec!["`PaymentService` names no purpose"];
    let result = told(&[(PATH, SERVING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenABannedWordIsOnlyPartOfAWord() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(PATH, MESSAGING)]);
    assert_eq!(result, expected);
}
