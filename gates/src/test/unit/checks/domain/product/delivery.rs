use super::product;
use crate::kit::messages;
use gate::checks::domain::product::delivery;

const HANDLER: &str = "src/main/a/infrastructure/in/web/pay.rs";
const MAPPER: &str = "src/main/a/infrastructure/in/web/pay_mapper.rs";
const REFUND: (&str, &str) = (
    "src/main/a/application/refund.rs",
    "pub struct Refund;\nimpl Refund {\n    pub fn run(&self) {}\n}\n",
);
const CHAINED: &str = "use crate::a::application::{pay::Pay, refund::Refund};\nfn serve() {\n    Pay::new().run();\n    Refund::new().run();\n}\n";
const PATHED: &str = "use crate::a::application::{pay::Pay, refund::Refund};\nfn serve(p: &Pay, r: &Refund) {\n    Pay::run(p);\n    Refund::run(r);\n}\n";
const UNRELATED: &str = "fn read(q: &Query) {\n    q.headers.run();\n    q.params.run();\n}\n";
const LOOKALIKE: &str = "use crate::checkout::domain::cart::Cart;\n";
const FOLDERED: &str = "src/main/a/infrastructure/in/web/mapper/mod.rs";
const PAY: (&str, &str) = (
    "src/main/a/application/pay.rs",
    "pub struct Pay;\nimpl Pay {\n    pub fn run(&self) {}\n}\n",
);
const BRANCHY: &str = "fn take(a: u8) {\n    if a > 0 {}\n    if a > 1 {}\n    if a > 2 {}\n}\n";
const TWO: &str = "use crate::a::application::{pay::Pay, refund::Refund};\nfn serve(all: &All) {\n    all.pay.run();\n    all.refund.run();\n}\n";
const SAME: &str = "use crate::a::application::pay::Pay;\nfn serve(all: &All) {\n    all.pay.run();\n    all.pay.run();\n}\n";
const APART: &str = "fn pay(all: &All) {\n    all.pay.run();\n}\nfn refund(all: &All) {\n    all.refund.run();\n}\n";
const ONE: &str =
    "use crate::a::application::pay::Pay;\nfn read(all: &All) {\n    all.pay.run();\n}\n";
const OUTWARD: &str = "use crate::a::infrastructure::out::db::Db;\n";

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(delivery(&product(files)).violations)
}

#[test]
fn shouldReportTheFunctionWhenItIsTooComplexOutsideAMapper() {
    let expected = vec!["line 1: complexity 4 in `in/`, limit 3 outside a mapper"];
    let result = told(&[(HANDLER, BRANCHY)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAMapperIsComplex() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(MAPPER, BRANCHY)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheFunctionWhenItCallsTwoUseCases() {
    let expected = vec!["line 2: calls 2 use cases"];
    let result = told(&[(HANDLER, TWO), PAY, REFUND]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenItCallsOneUseCaseTwice() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(HANDLER, SAME), PAY, REFUND]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTwoFunctionsCallOneEach() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(HANDLER, APART), PAY, REFUND]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheMapperWhenItCallsAUseCase() {
    let expected = vec!["a mapper calls a use case"];
    let result = told(&[(MAPPER, ONE), PAY, REFUND]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheMapperWhenItDependsOnOut() {
    let expected = vec!["a mapper depends on `out/`"];
    let result = told(&[(MAPPER, OUTWARD)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheFunctionWhenItCallsOnWhatConstructorsReturn() {
    let expected = vec!["line 2: calls 2 use cases"];
    let result = told(&[(HANDLER, CHAINED), PAY, REFUND]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheFunctionWhenItCallsThroughThePathsOfTypes() {
    let expected = vec!["line 2: calls 2 use cases"];
    let result = told(&[(HANDLER, PATHED), PAY, REFUND]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheUnitReachesNoUseCase() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(HANDLER, UNRELATED), PAY]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAFolderOnlyEndsInOut() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(MAPPER, LOOKALIKE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheMapperIsAFolder() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(FOLDERED, BRANCHY)]);
    assert_eq!(result, expected);
}
