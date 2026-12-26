use crate::kit::shapes::production;

#[test]
fn shouldReportTypeWhenFiveFieldsAreNamed() {
    let expected = 1;
    let result = production("struct Held { a0: u8, b0: u8, c0: u8, d0: u8, e0: u8 }\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeWhenFiveFieldsAreOrdered() {
    let expected = 1;
    let result = production("struct Held(u8, u8, u8, u8, u8);\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeWhenFiveFieldsAreInAVariant() {
    let expected = 1;
    let result = production("enum Held { One { a0: u8, b0: u8, c0: u8, d0: u8, e0: u8 } }\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeWhenFiveFieldsAreInAMacro() {
    let expected = 1;
    let result = production("lazy! {\n    struct Held(u8, u8, u8, u8, u8);\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeWhenAMacroRuleDeclaresFiveFields() {
    let expected = 1;
    let result = production("macro_rules! made {\n    ($name:ident) => {\n        struct $name { a0: u8, b0: u8, c0: u8, d0: u8, e0: u8 }\n    };\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportInterfaceWhenAMacroRuleDeclaresSixMethods() {
    let expected = 1;
    let result = production("macro_rules! made {\n    ($name:ident) => {\n        trait $name { fn a0(); fn b0(); fn c0(); fn d0(); fn e0(); fn f0(); }\n    };\n}\n").len();
    assert_eq!(result, expected);
}
