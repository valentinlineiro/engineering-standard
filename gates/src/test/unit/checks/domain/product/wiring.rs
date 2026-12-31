use super::architecture::read;
use super::assembly::{CALLER, WIRING};
use crate::kit::messages;
use gate::checks::domain::product::assembly;

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(assembly(&read(files)).violations)
}

const UNSIZED: &str = "fn wire<S: ?Sized>(s: &S) {\n    go(s);\n}\n";
const RECOVERING: &str = "fn wire() {\n    go(open().unwrap_or_default());\n}\n";
const ITERATING: &str = "fn wire(v: V) {\n    go(v.into_iter());\n}\n";
const MATCHING: &str = "fn wire(v: V) {\n    go(matches!(v, V::A));\n}\n";
const CONSTANT: &str = "const ON: bool = A && B;\n";
const DOTENV: &str = "fn run() {\n    dotenvy::var(\"A\");\n}\n";

#[test]
fn shouldReportNothingWhenAParameterMayBeUnsized() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(WIRING, UNSIZED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheWiringWhenItRecoversFromAnError() {
    let expected = vec!["line 2: composition/ holds no control flow"];
    let result = told(&[(WIRING, RECOVERING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheWiringWhenItIterates() {
    let expected = vec!["line 2: composition/ holds no control flow"];
    let result = told(&[(WIRING, ITERATING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheWiringWhenAMacroBranches() {
    let expected = vec!["line 2: composition/ holds no control flow"];
    let result = told(&[(WIRING, MATCHING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheWiringWhenAConstantShortCircuits() {
    let expected = vec!["line 1: composition/ holds no control flow"];
    let result = told(&[(WIRING, CONSTANT)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheUnitWhenItReadsADotFile() {
    let expected = vec!["only infrastructure/out/config/ reads the environment: `dotenvy::var`"];
    let result = told(&[(CALLER, DOTENV)]);
    assert_eq!(result, expected);
}
