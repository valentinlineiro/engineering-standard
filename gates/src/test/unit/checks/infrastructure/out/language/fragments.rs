use crate::kit::naming::{Flagged, judged, letter};

#[test]
fn shouldReportLetterWhenAMacroBodyDeclaresIt() {
    let expected = vec![letter(Flagged { line: 2, name: "x" })];
    let result = judged("fn set() {\n    vec![{ let mut x = 1; x }];\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenAMacroArgumentBindsIt() {
    let expected = 1;
    let result = judged("fn set() {\n    assert!([0].iter().any(|x| *x == 0));\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenAMacroRuleBindsAPattern() {
    let expected = 1;
    let result =
        judged("macro_rules! made {\n    () => {\n        let (total, q) = (1, 2);\n    };\n}\n")
            .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenAMacroRuleTakesAParameter() {
    let expected = 1;
    let result =
        judged("macro_rules! made {\n    () => {\n        fn set(q: u8) {}\n    };\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenAMacroLoopBindsIt() {
    let expected = 1;
    let result = judged("lazy! {\n    for q in [1] {}\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenAMacroDeclaresALifetime() {
    let expected = 1;
    let result = judged("lazy! {\n    struct Held<'z>(&'z u8);\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenAMacroDeclaresADrawer() {
    let expected = 1;
    let result = judged("lazy! {\n    mod utils {}\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNameWhenAMacroModuleDeclaresADrawer() {
    let expected = 1;
    let result = judged("lazy! {\n    mod held {\n        struct DateHelper;\n    }\n}\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassMacroBodyWhenItOnlyUsesNames() {
    let expected: Vec<String> = Vec::new();
    let result = judged(
        "fn set(held: *const u8) {\n    for i in 0..1 {\n        check!(held as *const u8, i > 0);\n    }\n}\n",
    );
    assert_eq!(result, expected);
}
