use super::product;
use gate::checks::domain::product::shapes;

/// The rule and path of each finding on these units.
fn said(files: &[(&str, &str)]) -> Vec<String> {
    let violations = shapes(&product(files)).violations.into_iter();
    violations
        .map(|found| format!("{} {}", found.rule, found.path))
        .collect()
}

fn production(text: &str) -> Vec<String> {
    said(&[("src/main/a.rs", text)])
}

struct Block<'held> {
    head: &'held str,
    count: usize,
}

fn methods(found: Block<'_>) -> String {
    let Block { head, count } = found;
    let methods: String = (0..count)
        .map(|at| format!("    pub fn m{at}0() {{}}\n"))
        .collect();
    format!("{head} {{\n{methods}}}\n")
}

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

#[test]
fn shouldPassTypeWhenItIsWithinEveryLimit() {
    let expected: Vec<String> = Vec::new();
    let result = production(
        &("struct Held(u8, u8, u8, u8);\n".to_string()
            + &methods(Block {
                head: "impl Held",
                count: 5,
            })
            + "impl Held {\n    fn hidden() {}\n}\n"),
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeWhenItsImplsAddSixPublicMethods() {
    let expected = vec!["CLS-1 src/main/a.rs".to_string()];
    let result = said(&[
        (
            "src/main/a.rs",
            &("pub struct Held<Value>(Value);\n".to_string()
                + &methods(Block {
                    head: "impl<Value> Held<Value>",
                    count: 3,
                })),
        ),
        (
            "src/main/b.rs",
            "impl<Value> Show for a::Held<Value> {\n    fn one() {}\n    fn two() {}\n    fn three() {}\n}\n",
        ),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeWhenItPassesAHundredLines() {
    let expected = vec!["CLS-1 src/main/a.rs".to_string()];
    let body = "        one();\n".repeat(97);
    let text = format!("struct Held;\nimpl Held {{\n    fn run() {{\n{body}    }}\n}}\n");
    let result = production(&text);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTypeWhenANamesakeHoldsTheBlock() {
    let expected: Vec<String> = Vec::new();
    let text = "struct Held;\n".to_string()
        + &methods(Block {
            head: "impl Held",
            count: 3,
        });
    let result = said(&[("src/main/a.rs", &text), ("src/main/b.rs", &text)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportInterfaceWhenItHasSixMethods() {
    let expected = vec!["INT-1 src/main/a.rs".to_string()];
    let six = "trait Held {\n    fn a0(); fn b0(); fn c0(); fn d0(); fn e0();\n    fn f0() {}\n}\n";
    let five = "trait Kept {\n    type Item;\n    const LIMIT: u8;\n    fn a0(); fn b0(); fn c0(); fn d0(); fn e0();\n}\n";
    let result = production(&format!("{six}{five}"));
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTypeWhenTheBlocksBelongToDifferentTypes() {
    let three = |head| methods(Block { head, count: 3 });
    let same = format!("struct Same;\n{}", three("impl Same"));
    let under = |system| {
        let condition = format!("#[cfg({system})]\n");
        condition.clone() + &same.replace("impl", &(condition.clone() + "impl"))
    };
    let written = [
        format!("mod first {{\n{same}}}\nmod second {{\n{same}}}\n"),
        under("unix") + &under("windows"),
        three("impl<Value> One for Value") + &three("impl<Value> Two for Value"),
        three("impl One for u8") + &three("impl Two for u8"),
        same.replace("Same", "Path") + &three("impl Mine for std::path::Path"),
    ];
    let expected = vec![0; written.len()];
    let result: Vec<usize> = written.iter().map(|text| production(text).len()).collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTypeWhenABlockInAnotherModuleAddsToIt() {
    let three = |head| methods(Block { head, count: 3 });
    let near = three("impl Held");
    let far = three("impl super::Held");
    let text = format!("struct Held;\n{near}mod more {{\n{far}}}\n");
    let expected = 1;
    let result = production(&text).len();
    assert_eq!(result, expected);
}
