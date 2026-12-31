use super::architecture::read;
use crate::kit::messages;
use gate::checks::domain::product::assembly;

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(assembly(&read(files)).violations)
}

pub(super) const PORT: (&str, &str) = (
    "src/main/a/application/port.rs",
    "pub trait Store {\n    fn put(&self);\n}\n",
);
const ADAPTER: (&str, &str) = (
    "src/main/a/infrastructure/out/db.rs",
    "pub struct Db;\nimpl Db {\n    pub fn open() -> Db {\n        Db\n    }\n}\nimpl Store for Db {\n    fn put(&self) {}\n}\n",
);
pub(super) const CALLER: &str = "src/main/a/infrastructure/in/cli.rs";
pub(super) const WIRING: &str = "src/main/composition/a/wire.rs";
pub(super) const UNIT: &str = "fn run() {\n    go(&Db);\n}\n";
const CALLED: &str = "fn run() {\n    Db::open();\n}\n";
const LITERAL: &str = "fn run() {\n    go(Db {});\n}\n";
const NAMED: &str =
    "use crate::a::infrastructure::out::db::Db;\nfn run(found: &Db) {\n    go(Kind::Db);\n}\n";
const BRANCHING: &str = "fn wire(on: bool) {\n    if on {\n        go();\n    }\n}\n";
const CLOSURE: &str = "fn wire() {\n    go(|| 1);\n}\n";
const TRYING: &str = "fn wire() -> Result<(), ()> {\n    go()?;\n    Ok(())\n}\n";
const PLAIN: &str = "fn wire() {\n    go(Db::open());\n}\n";
const READING: &str = "use std::env;\nfn run() {\n    env::var(\"A\");\n}\n";
const ARGUED: &str = "fn run() {\n    std::env::args_os();\n}\n";
const CONFIG: &str = "src/main/a/infrastructure/out/config/env.rs";

#[test]
fn shouldReportTheCallerWhenItPassesAnAdapterItBuilds() {
    let expected = vec!["`Db` is built outside composition/"];
    let result = told(&[PORT, ADAPTER, (CALLER, UNIT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCallerWhenItCallsTheAdapter() {
    let expected = vec!["`Db` is built outside composition/"];
    let result = told(&[PORT, ADAPTER, (CALLER, CALLED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCallerWhenItWritesTheAdapterOut() {
    let expected = vec!["`Db` is built outside composition/"];
    let result = told(&[PORT, ADAPTER, (CALLER, LITERAL)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheAdapterIsOnlyNamed() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, ADAPTER, (CALLER, NAMED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheTypeImplementsNoApplicationContract() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[ADAPTER, (CALLER, UNIT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheWiringBuildsTheAdapter() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, ADAPTER, (WIRING, PLAIN)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheWiringWhenItBranches() {
    let expected = vec!["line 1: composition/ holds no control flow"];
    let result = told(&[(WIRING, BRANCHING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheWiringWhenItHoldsACallback() {
    let expected = vec!["line 2: composition/ holds no control flow"];
    let result = told(&[(WIRING, CLOSURE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheWiringWhenItHandlesAnError() {
    let expected = vec!["line 2: composition/ holds no control flow"];
    let result = told(&[(WIRING, TRYING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheUnitWhenItReadsTheEnvironment() {
    let expected = vec!["only infrastructure/out/config/ reads the environment: `std::env::var`"];
    let result = told(&[(CALLER, READING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheConfigReadsTheEnvironment() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(CONFIG, READING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheArgumentsAreRead() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(CALLER, ARGUED)]);
    assert_eq!(result, expected);
}
