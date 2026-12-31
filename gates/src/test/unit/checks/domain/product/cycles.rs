use super::architecture::read;
use crate::kit::messages;
use gate::checks::domain::product::boundaries;

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(boundaries(&read(files)).violations)
}

const APP: (&str, &str) = (
    "Cargo.toml",
    "[package]\nname = \"sample\"\n\n[dependencies]\nkernel = { path = \"kernel\" }\n",
);
const KERNEL: (&str, &str) = ("kernel/Cargo.toml", "[package]\nname = \"kernel\"\n");
const BILL: (&str, &str) = ("kernel/src/main/b/domain/bill.rs", "pub struct Bill;\n");
const ENTRY: (&str, &str) = ("kernel/src/main/b/mod.rs", "pub struct Bill;\n");
const ADAPTER: &str = "src/main/a/infrastructure/out/db.rs";
const OTHER: &str = "src/main/b/infrastructure/out/db.rs";
const DOMAIN: &str = "src/main/b/domain/order.rs";
const DEEP: &str = "use kernel::b::domain::bill::Bill;\n";
const ENTERED: &str = "use kernel::b::Bill;\n";
const BACK: &str = "use crate::a::Order;\n";
const OWN: (&str, &str) = ("src/main/a/mod.rs", "pub struct Order;\n");
const SHARED: &str = "src/main/shared/id.rs";
const PINNED: &str = "pub struct Id(u8);\nimpl Id {\n    pub fn grow(self: Pin<&mut Self>) {}\n}\n";
const ASSOCIATED: &str = "pub struct Id(u8);\nimpl Id {\n    pub fn grow(id: &mut Self) {}\n}\n";
const COUNTED: &str = "pub static mut N: u8 = 1;\n";
const GENERATED: &str = "pub struct Id(u8);\nmacro_rules! raw {\n    () => {\n        pub fn raw(&self) -> u8 {\n            self.0\n        }\n    };\n}\nimpl Id {\n    raw!();\n}\n";

#[test]
fn shouldReportTheAdapterWhenItReachesInsideAModuleOfAnotherCrate() {
    let expected = vec!["`crate::b::domain::bill::Bill` is not in the public entry of module b"];
    let result = told(&[APP, KERNEL, BILL, ENTRY, (ADAPTER, DEEP)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheDomainWhenItDependsOnAModuleOfAnotherCrate() {
    let expected = vec![
        "only infrastructure/ and composition/ may depend on another module: `crate::b::Bill`",
    ];
    let result = told(&[APP, KERNEL, ENTRY, (DOMAIN, ENTERED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNoCycleWhenTheModuleIsOfAnotherCrate() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[APP, KERNEL, ENTRY, (ADAPTER, ENTERED), (OTHER, BACK), OWN]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSharedWhenAPinnedValueMutates() {
    let expected = vec!["`grow` is free or mutates its value: shared/ holds values and errors"];
    let result = told(&[(SHARED, PINNED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSharedWhenAMemberMutatesItsValue() {
    let expected = vec!["`grow` is free or mutates its value: shared/ holds values and errors"];
    let result = told(&[(SHARED, ASSOCIATED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSharedWhenItHoldsMutableState() {
    let expected = vec!["`N` is free or mutates its value: shared/ holds values and errors"];
    let result = told(&[(SHARED, COUNTED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAMacroWritesAMethod() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(SHARED, GENERATED)]);
    assert_eq!(result, expected);
}
