use super::{CODE, Staged, file, paths, product};
use gate::checks::domain::contents::Tracked;
use gate::checks::domain::product::{Scanned, layout, units};

fn outside(files: &[(&str, &str)]) -> Vec<String> {
    paths(layout(Scanned {
        units: &product(files),
        strays: &[],
    }))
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

#[test]
fn shouldReportNothingWhenTheUnitOnlyDeclaresTypes() {
    let expected: Vec<String> = Vec::new();
    let types = "// the licence\n#[cfg(any(\n    unix,\n))]\nmod a; // first\nextern crate alloc;\n\
                 #[derive(Debug)]\npub struct A;\npub enum B {}\ntype C = A;\npub trait D {\n    fn e();\n}\n";
    let result = outside(&[("src/types.rs", types)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenACommentHidesItsCode() {
    let expected = vec!["src/a.rs".to_string()];
    let result = outside(&[("src/a.rs", "use core::fmt /*\n// */; pub fn b() {}\n")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenItPullsCodeFromAFileThatIsNoUnit() {
    // Once for the macro that is no declaration, once per file it pulls.
    let expected = vec!["src/lib.rs".to_string(); 3];
    let pulling = "#[path = \"a.txt\"]\nmod a;\ninclude!(concat!(\"b\", \".inc\"));\n";
    let result = outside(&[("src/lib.rs", pulling)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenThePathItNamesIsAUnit() {
    let expected: Vec<String> = Vec::new();
    let result = outside(&[
        ("src/test/it/main.rs", "#[path = \"../kit/a.rs\"]\nmod a;\n"),
        ("src/test/kit/a.rs", CODE),
    ]);
    assert_eq!(result, expected);
}

fn stray(tracked: &[Tracked]) -> Vec<String> {
    let found = units(tracked).expect("units");
    paths(layout(Scanned {
        units: &[],
        strays: &found.strays,
    }))
}

#[test]
fn shouldReportLinkWhenItSitsUnderSrc() {
    let expected = vec!["src/main/a".to_string()];
    let link = Tracked {
        link: true,
        ..file(Staged {
            path: "src/main/a",
            text: "../../stuff",
        })
    };
    let result = stray(&[link]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportManifestWhenItSitsUnderSrc() {
    let expected = vec!["src/main/a/Cargo.toml".to_string()];
    let result = stray(&[file(Staged {
        path: "src/main/a/Cargo.toml",
        text: "",
    })]);
    assert_eq!(result, expected);
}
