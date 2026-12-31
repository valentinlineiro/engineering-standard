use super::architecture::read;
use crate::kit::messages;
use gate::checks::domain::product::boundaries;

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(boundaries(&read(files)).violations)
}

const DOMAIN: &str = "src/main/a/domain/order.rs";
const ADAPTER: &str = "src/main/a/infrastructure/out/db.rs";
const WIRING: &str = "src/main/composition/a/wire.rs";
const OTHER: (&str, &str) = ("src/main/b/mod.rs", "pub struct Bill;\n");
const INNER: (&str, &str) = ("src/main/b/domain/bill.rs", "pub struct Bill;\n");
const ENTERED: &str = "use crate::b::Bill;\n";
const DEEP: &str = "use crate::b::domain::bill::Bill;\n";
const ASSOCIATED: &str = "use crate::b::Bill::new;\n";
const WHOLE: &str = "use crate::b::*;\n";
const BACK: (&str, &str) = (
    "src/main/b/infrastructure/out/http.rs",
    "use crate::a::Order;\n",
);
const ENTRY: (&str, &str) = ("src/main/a/mod.rs", "pub struct Order;\n");
const VALUE: &str =
    "pub struct Id(u8);\nimpl Id {\n    pub fn raw(&self) -> u8 {\n        self.0\n    }\n}\n";
const BEHAVING: &str = "pub trait Named {}\n";
const FREE: &str = "pub fn now() -> u8 {\n    1\n}\n";
const MUTATING: &str =
    "pub struct Id(u8);\nimpl Id {\n    pub fn grow(&mut self) {\n        self.0 += 1;\n    }\n}\n";
const SHARED: &str = "src/main/shared/id.rs";

#[test]
fn shouldReportTheDomainWhenItDependsOnAnotherModule() {
    let expected = vec![
        "only infrastructure/ and composition/ may depend on another module: `crate::b::Bill`",
    ];
    let result = told(&[(DOMAIN, ENTERED), OTHER]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenInfrastructureUsesThePublicEntry() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(ADAPTER, ENTERED), OTHER]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheWiringUsesThePublicEntry() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(WIRING, ENTERED), OTHER, ENTRY]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItReachesInsideAnotherModule() {
    let expected = vec!["`crate::b::domain::bill::Bill` is not in the public entry of module b"];
    let result = told(&[(ADAPTER, DEEP), OTHER, INNER]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItImportsAllOfAnotherModule() {
    let expected = vec!["`crate::b::*` is not in the public entry of module b"];
    let result = told(&[(ADAPTER, WHOLE), OTHER]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheEntryTypeIsAskedForAMember() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(ADAPTER, ASSOCIATED), OTHER, INNER]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBothEndsWhenTwoModulesDependOnEachOther() {
    let expected = vec![
        "modules a and b depend on each other",
        "modules b and a depend on each other",
    ];
    let result = told(&[(ADAPTER, ENTERED), OTHER, BACK, ENTRY]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenSharedHoldsAValue() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(SHARED, VALUE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSharedWhenItDeclaresATrait() {
    let expected = vec!["`Named` is a trait: shared/ holds values and errors"];
    let result = told(&[(SHARED, BEHAVING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSharedWhenItHoldsAFreeFunction() {
    let expected = vec!["`now` is free or mutates its value: shared/ holds values and errors"];
    let result = told(&[(SHARED, FREE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSharedWhenAValueMutates() {
    let expected = vec!["`grow` is free or mutates its value: shared/ holds values and errors"];
    let result = told(&[(SHARED, MUTATING)]);
    assert_eq!(result, expected);
}
