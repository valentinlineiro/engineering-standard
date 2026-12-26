use crate::kit::bodies::{io, named_paths};

#[test]
fn shouldListEachLeafWhenAUseGroupsThem() {
    let expected = vec!["a::b", "a::c::d", "a", "e::f", "g"];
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
