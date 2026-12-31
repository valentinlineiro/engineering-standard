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
const INPUT: (&str, &str) = (
    "src/main/a/application/paying.rs",
    "pub trait Paying {\n    fn run(&self);\n}\n",
);
const IMPLEMENTING: &str = "pub struct Pay;\nimpl Paying for Pay {\n    fn run(&self) {}\n}\nimpl Drop for Pay {\n    fn drop(&mut self) {}\n}\n";
const ASSOCIATED: &str = "pub struct Pay;\nimpl Pay {\n    pub fn open() -> Result<Self, ()> {\n        Ok(Pay)\n    }\n    pub fn run(db: &Db) {}\n}\n";
const SHARED: &str = "pub struct Pay;\nimpl Pay {\n    pub fn run(self: Arc<Self>) {}\n}\n";
const PRIVATE: &str = "struct Total;\nimpl Total {\n    pub fn add(&self) {}\n}\npub fn pay() {}\n";
const NESTED: &str = "use crate::a::application::billing::refund::refund;\npub fn pay() {}\n";
const BILLING: (&str, &str) = (
    "src/main/a/application/billing/refund.rs",
    "pub fn refund() {}\n",
);
const ELSEWHERE: &str = "use crate::b::application::refund::Port;\npub fn pay() {}\n";
const ENTERING: (&str, &str) = (
    "src/main/a/application/mod.rs",
    "pub fn pay() {\n    refund::refund();\n}\n",
);
const LOCALS: &str = "pub fn pay(service: u8) {\n    let workflow = service;\n}\n";
const FILED: (&str, &str) = (
    "src/main/a/application/payment_manager.rs",
    "pub fn pay() {}\n",
);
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

#[test]
fn shouldReportNothingWhenTheEntryIsOfAnApplicationContract() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(PATH, IMPLEMENTING), INPUT]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheEntryIsBesideAFallibleConstructor() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(PATH, ASSOCIATED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheEntryWritesTheTypeOfSelf() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(PATH, SHARED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAPrivateTypeHasMethods() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(PATH, PRIVATE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheUseCaseWhenItImportsOneInAFolder() {
    let expected = vec!["depends on the use case `refund`"];
    let result = told(&[(PATH, NESTED), BILLING]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheSameNameIsOfAnotherModule() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(PATH, ELSEWHERE), OTHER]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheModuleWhenItCallsItsChild() {
    let expected = vec!["depends on the use case `refund`"];
    let result = told(&[ENTERING, OTHER]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenOnlyLocalsSayABannedWord() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(PATH, LOCALS)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheNameWhenTheFileSaysIt() {
    let expected = vec!["`payment_manager` names no purpose"];
    let result = told(&[FILED]);
    assert_eq!(result, expected);
}
