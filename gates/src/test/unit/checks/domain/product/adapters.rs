use super::architecture::read;
use super::assembly::{CALLER, PORT, UNIT, WIRING};
use crate::kit::messages;
use gate::checks::domain::product::assembly;

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(assembly(&read(files)).violations)
}

const ELSEWHERE: &str = "src/main/b/infrastructure/out/run.rs";
const DB: &str = "src/main/a/infrastructure/out/db.rs";
const PLAIN: (&str, &str) = (DB, "pub struct Db;\nimpl Store for Db {}\n");
const FORWARDED: (&str, &str) = (
    DB,
    "use std::sync::Arc;\nimpl<T: Store> Store for Arc<T> {}\n",
);
const SHARING: &str = "fn run() {\n    Arc::new(1);\n}\n";
const STANDARD: &str = "use std::process::Db;\nfn run() {\n    Db::open();\n}\n";
const MODELLED: &str = "use crate::b::domain::Db;\nfn run() {\n    Db::open();\n}\n";
const IMPORTING: &str = "use crate::a::infrastructure::out::db::Db;\nfn run() {\n    go(Db);\n}\n";
const DOUBLE: (&str, &str) = (
    "src/test/doubles/db.rs",
    "pub struct Db;\nimpl Store for Db {}\n",
);
const BORROWED: (&str, &str) = (
    DB,
    "use percent_encoding::Store;\npub struct Db;\nimpl Store for Db {}\n",
);
const RULE: (&str, &str) = (
    "src/main/a/application/pay.rs",
    "pub struct Db;\nimpl Store for Db {}\n",
);
const CORE: (&str, &str) = (
    "core/src/main/a/application/port.rs",
    "pub trait Store {}\n",
);
const KERNEL: (&str, &str) = ("core/Cargo.toml", "[package]\nname = \"core_kit\"\n");
const TURBOFISH: &str = "fn run() {\n    Db::<u8>::open();\n}\n";
const BRACKETED: &str = "fn run() {\n    <Db>::open();\n}\n";
const QUALIFIED: &str = "fn run() {\n    <Db as Default>::default();\n}\n";
const GENERIC: &str = "fn run() {\n    go(Db::<u8> { c: 1 });\n}\n";
const MATCHED: &str =
    "fn run(d: Db) {\n    match d {\n        Db::Mem => go(),\n        Db => go(),\n    }\n}\n";
const TESTED: &str = "fn run(d: Db) {\n    if let Db::Mem = d {\n        go();\n    }\n}\n";
const ANNOTATED: &str = "fn run() {\n    let found: Db = Db;\n}\n";
const CONSTANT: &str = "fn run() {\n    go(Db::TABLE);\n}\n";

#[test]
fn shouldReportNothingWhenAForwardingImplNamesAForeignType() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, FORWARDED, (CALLER, SHARING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheNameComesFromAnotherCrate() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, PLAIN, (ELSEWHERE, STANDARD)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheNameComesFromTheDomain() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, PLAIN, (ELSEWHERE, MODELLED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCallerWhenItImportsTheAdapter() {
    let expected = vec!["`Db` is built outside composition/"];
    let result = told(&[PORT, PLAIN, (CALLER, IMPORTING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenOnlyATestImplementsTheContract() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, DOUBLE, (CALLER, UNIT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheTraitIsFromElsewhere() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, BORROWED, (CALLER, UNIT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheImplementorIsNoInfrastructure() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, RULE, (CALLER, UNIT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCallerWhenTheContractIsOfAnotherCrate() {
    let expected = vec!["`Db` is built outside composition/"];
    let result = told(&[KERNEL, CORE, PLAIN, (CALLER, UNIT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItIsBuiltWithATurbofish() {
    let expected = vec!["`Db` is built outside composition/"];
    let result = told(&[PORT, PLAIN, (CALLER, TURBOFISH)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItIsBuiltInBrackets() {
    let expected = vec!["`Db` is built outside composition/"];
    let result = told(&[PORT, PLAIN, (CALLER, BRACKETED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItIsBuiltThroughATrait() {
    let expected = vec!["`Db` is built outside composition/"];
    let result = told(&[PORT, PLAIN, (CALLER, QUALIFIED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenAGenericOneIsWrittenOut() {
    let expected = vec!["`Db` is built outside composition/"];
    let result = told(&[PORT, PLAIN, (CALLER, GENERIC)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheAdapterIsMatched() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, PLAIN, (CALLER, MATCHED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheAdapterIsTestedByPattern() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, PLAIN, (CALLER, TESTED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAConstantOfTheAdapterIsRead() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, PLAIN, (CALLER, CONSTANT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheAdapterWhenItsBindingNamesItsType() {
    let expected = vec!["`Db` is built outside composition/"];
    let result = told(&[PORT, PLAIN, (CALLER, ANNOTATED)]);
    assert_eq!(result, expected);
}
