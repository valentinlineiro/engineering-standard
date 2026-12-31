use super::product;
use gate::checks::domain::product::{Products, encoding};

fn found(text: &str) -> usize {
    let units = product(&[("src/main/a.rs", text)]);
    let (strays, packages) = (Vec::new(), Vec::new());
    let products = Products {
        units,
        strays,
        packages,
        allowed: Vec::new(),
    };
    encoding(&products).violations.len()
}

#[test]
fn shouldReportNameWhenAnInterfaceCarriesAPrefix() {
    let expected = 1;
    let result = found("trait IRepository {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenALocalCarriesAMemberPrefix() {
    let expected = 1;
    let result = found("fn set() {\n    let m_count = 0;\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenALocalIsTaggedAsText() {
    let expected = 1;
    let result = found("fn set() {\n    let strName = 0;\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenALocalIsTaggedAsBoolean() {
    let expected = 1;
    let result = found("fn set() {\n    let bDone = 0;\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenAFieldIsTaggedAsCount() {
    let expected = 1;
    let result = found("struct Held {\n    n_rows: u8,\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenAFunctionIsTaggedAsPointer() {
    let expected = 1;
    let result = found("fn p_value() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNameWhenItIsIterator() {
    let expected = 0;
    let result = found("trait Iterator {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNameWhenItStartsWithIo() {
    let expected = 0;
    let result = found("trait IOSource {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNameWhenItIsATypeStartingWithI() {
    let expected = 0;
    let result = found("struct IPhone;\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNameWhenItIsABareTag() {
    let expected = 0;
    let result = found("fn set(str: u8) {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNameWhenItEndsWithATag() {
    let expected = 0;
    let result = found("fn set(name_str: u8) {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNameWhenTheTagIsFollowedByDigits() {
    let expected = 0;
    let result = found("fn p99() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNameWhenTheTagIsInsideAWord() {
    let expected = 0;
    let result = found("fn number() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNameWhenItIsAConstant() {
    let expected = 0;
    let result = found("const N_ROWS: u8 = 0;\n");
    assert_eq!(result, expected);
}
