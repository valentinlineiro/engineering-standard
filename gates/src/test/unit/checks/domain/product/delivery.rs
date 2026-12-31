use super::product;
use crate::kit::messages;
use gate::checks::domain::product::delivery;

const HANDLER: &str = "src/main/a/infrastructure/in/web/pay.rs";
const MAPPER: &str = "src/main/a/infrastructure/in/web/pay_mapper.rs";
const PAY: (&str, &str) = (
    "src/main/a/application/pay.rs",
    "pub struct Pay;\nimpl Pay {\n    pub fn run(&self) {}\n}\n",
);
const BRANCHY: &str = "fn take(a: u8) {\n    if a > 0 {}\n    if a > 1 {}\n    if a > 2 {}\n}\n";
const TWO: &str = "fn serve(all: &All) {\n    all.pay.run();\n    all.refund.run();\n}\n";
const SAME: &str = "fn serve(all: &All) {\n    all.pay.run();\n    all.pay.run();\n}\n";
const APART: &str = "fn pay(all: &All) {\n    all.pay.run();\n}\nfn refund(all: &All) {\n    all.refund.run();\n}\n";
const ONE: &str = "fn read(all: &All) {\n    all.pay.run();\n}\n";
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
    let expected = vec!["line 1: calls 2 use cases"];
    let result = told(&[(HANDLER, TWO), PAY]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenItCallsOneUseCaseTwice() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(HANDLER, SAME), PAY]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTwoFunctionsCallOneEach() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(HANDLER, APART), PAY]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheMapperWhenItCallsAUseCase() {
    let expected = vec!["a mapper calls a use case"];
    let result = told(&[(MAPPER, ONE), PAY]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheMapperWhenItDependsOnOut() {
    let expected = vec!["a mapper depends on `out/`"];
    let result = told(&[(MAPPER, OUTWARD)]);
    assert_eq!(result, expected);
}
