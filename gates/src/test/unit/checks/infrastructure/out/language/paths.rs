use crate::kit::bodies::{io, named_paths};

#[test]
fn shouldListEachLeafWhenAUseGroupsThem() {
    let expected = vec!["a::b", "a::c::d", "a", "e::f::*", "g"];
    let result = named_paths("use a::{b, c::d as x, self};\nuse e::f::*;\nuse g;\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldListPathWhenItIsWrittenInFull() {
    let expected = vec!["a::Held", "std::fs::write"];
    let result = named_paths("fn set(held: a::Held) {\n    check!(std::fs::write(held));\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldGiveTheLineWhenAListedPathIsNamed() {
    let expected = Some(2);
    let result = io("use a::b;\nuse std::{fmt, fs};\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldGiveNoLineWhenNoListedPathIsNamed() {
    let expected = None;
    let result = io("use std::fmt;\nuse std::process::id;\nuse fsx::net;\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldGiveTheLineWhenAnImportedModuleLeadsToAListedPath() {
    let expected = Some(2);
    let result = io("use std::process;\nfn a() { process::Command::new(\"git\"); }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldGiveTheLineWhenSelfImportsTheModule() {
    let expected = Some(2);
    let result = io("use std::process::{self};\nfn a() { process::Command::new(\"git\"); }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldGiveTheLineWhenAGlobReachesAListedPath() {
    let expected = Some(1);
    let result = io("use std::process::*;\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldGiveTheLineWhenAGlobTakesTheWholeLibrary() {
    let expected = Some(1);
    let result = io("use std::*;\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldGiveTheLineWhenAListedPathStartsWithColons() {
    let expected = Some(1);
    let result = io("use ::std::fs;\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldGiveNoLineWhenOnlyAnAddressTypeIsNamed() {
    let expected = None;
    let result = io("use std::net;\nuse std::net::IpAddr;\nfn a(held: net::IpAddr) {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldGiveTheLineWhenASocketIsNamed() {
    let expected = Some(2);
    let result = io("use std::net;\nfn a() { net::TcpStream::connect(held); }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldListNoPathWhenAVisibilityNamesAModule() {
    let expected: Vec<String> = Vec::new();
    let result = named_paths("pub(in crate::a) fn go() {}\n");
    assert_eq!(result, expected);
}
