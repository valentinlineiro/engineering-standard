use crate::kit::marks::{counted, production, tested};

#[test]
fn shouldReportNumberWhenItIsAnArgument() {
    let expected = 1;
    let result = production("fn set() {\n    wait(30);\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNumberWhenItIsAFieldLength() {
    let expected = 1;
    let result = production("struct Held {\n    bytes: [u8; 32],\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNumberWhenItIsComparedInAMacro() {
    let expected = 1;
    let result = production("fn set() {\n    check!(size > 2.5);\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNumberWhenItBoundsARange() {
    let expected = 2;
    let result =
        production("fn set(size: i8) {\n    match size { 2..=9 => (), _ => () }\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNumberWhenItIsNamedATupleIndexOrZero() {
    let expected: Vec<String> = Vec::new();
    let result = production(
        "const SIZE: [u8; 32] = [7; 32];\nstatic MOST: u8 = 9;\nenum Held {\n    Full = 2,\n}\nfn set(held: (u8, u8, u8)) {\n    let size = held.2 + 0 + 1u8 + 0x01 - 1;\n    check!(held.2 > -1);\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNumberWhenItIsInATest() {
    let expected: Vec<String> = Vec::new();
    let result = tested("fn set() {\n    wait(30);\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNumberWhenItStandsInAVariantType() {
    let expected = vec![1];
    let result = counted(&["enum Held {\n    Bytes([u8; 32]),\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNumberWhenItStandsInAConstantClosure() {
    let expected = vec![1];
    let result = counted(&["const RUN: fn(u64) -> u64 = |held| held * 86400;\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNumberWhenItStandsInAStaticFunction() {
    let expected = vec![1];
    let result = counted(&["static RUN: () = {\n    fn set() {\n        wait(30);\n    }\n};\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNumberWhenAConstParameterNamesIt() {
    let expected = vec![0];
    let result = counted(&["struct Ring<const SIZE: usize = 32>;\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNumberWhenAThreadLocalNamesIt() {
    let expected = vec![0];
    let result = counted(&["thread_local! {\n    static LIMIT: u32 = const { 42 };\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNumberWhenAMacroConstantNamesIt() {
    let expected = vec![0];
    let result = counted(&["lazy! {\n    const WAIT: [u8; 2] = [30, 31];\n}\n"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNumberWhenAMacroVariantNamesIt() {
    let expected = vec![0];
    let result = counted(&[
        "lazy! {\n    #[repr(align(64))]\n    enum Held {\n        Left = 7,\n    }\n}\n",
    ]);
    assert_eq!(result, expected);
}
