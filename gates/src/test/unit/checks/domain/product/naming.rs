use super::{file, product};
use gate::checks::domain::product::{Products, naming, units};

/// What the names rules say of a unit at this path with this text.
fn said(found: (&str, &str)) -> Vec<String> {
    let products = Products {
        units: product(&[found]),
        strays: Vec::new(),
        packages: Vec::new(),
    };
    messages(&products)
}

fn messages(products: &Products) -> Vec<String> {
    let violations = naming(products).violations.into_iter();
    violations
        .map(|found| format!("{} {}", found.rule, found.message))
        .collect()
}

fn judged(text: &str) -> Vec<String> {
    said(("src/a_b.rs", text))
}

fn letter(found: (usize, &str)) -> String {
    format!("NAME-1 line {}: `{}` is a single letter", found.0, found.1)
}

fn empty_word(found: (usize, &str)) -> String {
    format!("NAME-2 line {}: `{}` names nothing", found.0, found.1)
}

#[test]
fn shouldReportLetterWhenItIsBound() {
    let expected = [(1, "x"), (1, "y"), (2, "z"), (3, "w")]
        .map(letter)
        .to_vec();
    let text = "fn set(x: u8, (y, _): (u8, u8)) {\n    let Some((_, z)) = None else { return };\n    match 1 { w => () }\n}\n";
    let result = judged(text);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassIndexWhenItIsALoopOrShortLambda() {
    let expected: Vec<String> = Vec::new();
    let text = "fn set() {\n    for (i, _) in [1].iter().enumerate() {}\n    let _ = [1].map(|k| k + 1);\n}\n";
    let result = judged(text);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportIndexWhenItNamesSomethingElse() {
    let expected = [(2, "i"), (3, "k"), (4, "n")].map(letter).to_vec();
    let text = "fn set() {\n    let i = 1;\n    let _ = [1].map(|k| {\n        for n in [k] {}\n    });\n}\n";
    let result = judged(text);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLetterWhenItIsALifetimeOrTypeParameter() {
    let expected = [(1, "a"), (1, "T")].map(letter).to_vec();
    let result = judged("struct Held<'a, T>(&'a T);\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLetterWhenAMacroBodyDeclaresIt() {
    let expected = vec![letter((2, "x"))];
    let result = judged("fn set() {\n    vec![{ let mut x = 1; x }];\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenItIsBannedOrSuffixed() {
    let expected = [
        (1, "Thing"),
        (2, "r#tmp"),
        (3, "UserData"),
        (4, "user_info"),
    ]
    .map(empty_word)
    .to_vec();
    let text = "struct Thing;\nfn r#tmp() {}\nstruct UserData;\nfn user_info(data: u8) {}\n";
    let result = judged(text);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSeriesWhenNumbersFollow() {
    let expected = [(1, "item1"), (1, "item2")].map(empty_word).to_vec();
    let result = judged("fn set(item1: u8) { let item2 = 1; let utf8 = 2; let utf16 = 3; }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenItsPathHoldsUtil() {
    let expected = vec!["NAME-4 `date_utils` is a junk drawer".to_string()];
    let result = said(("src/date_utils/at.rs", "fn set() {}\n"));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeWhenItEndsInHelper() {
    let expected = vec![
        "NAME-4 line 1: `PaymentHelper` is a junk drawer".to_string(),
        "NAME-4 line 2: `HTTPUtils` is a junk drawer".to_string(),
    ];
    let result = judged("struct PaymentHelper;\nmod HTTPUtils {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNameWhenCommonDoesNotEndIt() {
    let expected: Vec<String> = Vec::new();
    let result = judged("struct CommonStock;\nmod dateutils {}\nfn common() {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportPackageWhenItsNameIsMisc() {
    let expected = vec!["NAME-4 `misc` is a junk drawer".to_string()];
    let manifest = file(("Cargo.toml", "[package]\nname = \"misc\"\n"));
    let result = messages(&units(&[manifest]).expect("units"));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNamesWhenAMacroBodyDeclaresThemInAnyForm() {
    let written = [
        "fn set() {\n    assert!([0].iter().any(|x| *x == 0));\n}\n",
        "macro_rules! made {\n    () => {\n        let (total, q) = (1, 2);\n    };\n}\n",
        "macro_rules! made {\n    () => {\n        fn set(q: u8) {}\n    };\n}\n",
        "lazy! {\n    for q in [1] {}\n}\n",
        "lazy! {\n    struct Held<'z>(&'z u8);\n}\n",
        "lazy! {\n    mod utils {}\n}\n",
        "lazy! {\n    mod held {\n        struct DateHelper;\n    }\n}\n",
    ];
    let expected = vec![1; written.len()];
    let result: Vec<usize> = written.iter().map(|text| judged(text).len()).collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassMacroBodyWhenItOnlyUsesNames() {
    let expected: Vec<String> = Vec::new();
    let text = "fn set(held: *const u8) {\n    for i in 0..1 {\n        check!(held as *const u8, i > 0);\n    }\n}\n";
    let result = judged(text);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassGuardWhenItUsesAnIndex() {
    let expected: Vec<String> = Vec::new();
    let text = "fn set() {\n    for i in 0..1 {\n        match Some(1) {\n            Some(_) if i > 0 => (),\n            _ => (),\n        }\n    }\n}\n";
    let result = judged(text);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUppercaseNameWhenItCanOnlyBeABinding() {
    let expected = [(1, "T"), (2, "N")].map(letter).to_vec();
    let text = "fn set(T: u8) {\n    let N = T;\n    match N { E => () }\n}\n";
    let result = judged(text);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenAnUnderscoreOrDigitHidesIt() {
    let expected = [(1, "_tmp"), (2, "foo2")].map(empty_word).to_vec();
    let result = judged("fn set(_tmp: u8) {\n    let foo2 = 1;\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSeriesWhenTheNamesAreRaw() {
    let expected = [(1, "r#item1"), (1, "item2")].map(empty_word).to_vec();
    let result = judged("fn set(r#item1: u8, item2: u8) {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLetterWhenItIsALoopLabel() {
    let expected = vec![letter((2, "a"))];
    let result = judged("fn set() {\n    'a: loop {\n        break 'a;\n    }\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassIndexWhenAWhileLoopCountsWithIt() {
    let expected: Vec<String> = Vec::new();
    let result = judged(
        "fn set(size: u8) {\n    let mut i = 0;\n    while i < size {\n        i += 1;\n    }\n}\n",
    );
    assert_eq!(result, expected);
}
