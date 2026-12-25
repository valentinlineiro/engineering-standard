use super::{CODE, paths, product};
use gate::checks::domain::product::layout;

fn outside(files: &[(&str, &str)]) -> Vec<String> {
    paths(layout(&product(files)))
}

#[test]
fn shouldReportNothingWhenEveryUnitIsOnALayoutPath() {
    let expected: Vec<String> = Vec::new();
    let result = outside(&[
        ("src/main/main.rs", CODE),
        ("src/main/orders/mod.rs", CODE),
        ("src/main/orders/domain/order/mod.rs", CODE),
        ("src/main/orders/domain/shared/money.rs", CODE),
        ("src/main/orders/application/place.rs", CODE),
        (
            "src/main/orders/infrastructure/out/persistence/sql.rs",
            CODE,
        ),
        ("src/test/kit/mod.rs", CODE),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenItIsOutsideTheLayout() {
    let expected = vec![
        "src/lib.rs".to_string(),
        "src/main/orders/domain/order.rs".to_string(),
        "src/main/orders/infrastructure/in/http.rs".to_string(),
    ];
    let result = outside(&[
        ("src/lib.rs", CODE),
        ("src/main/orders/domain/order.rs", CODE),
        ("src/main/orders/infrastructure/in/http.rs", CODE),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenItsModuleTakesAReservedName() {
    let expected = vec!["src/main/domain/application/a.rs".to_string()];
    let result = outside(&[("src/main/domain/application/a.rs", CODE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheUnitOnlyDeclares() {
    let expected: Vec<String> = Vec::new();
    let declarations = "//! a\n#[cfg(unix)]\npub mod a;\npub(crate) use b::{\n    C,\n};\n";
    let result = outside(&[("src/lib.rs", declarations)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenItsModuleHasABody() {
    let expected = vec!["src/lib.rs".to_string()];
    let result = outside(&[("src/lib.rs", "mod a { pub fn b() {} }\n")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheUnitIsNotUnderSrc() {
    let expected: Vec<String> = Vec::new();
    let result = outside(&[("build.rs", CODE)]);
    assert_eq!(result, expected);
}
