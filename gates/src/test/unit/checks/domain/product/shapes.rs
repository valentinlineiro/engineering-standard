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

fn tall(statements: usize) -> String {
    let body = "        one();\n".repeat(statements);
    format!("struct Held;\nimpl Held {{\n    fn run() {{\n{body}    }}\n}}\n")
}

#[test]
fn shouldReportTypeWhenItPassesAHundredLines() {
    let expected = vec!["CLS-1 src/main/a.rs".to_string()];
    let result = production(&tall(97));
    assert_eq!(result, expected);
}

fn namesake() -> String {
    "struct Held;\n".to_string() + &three("impl Held")
}

fn three(head: &str) -> String {
    methods(Block { head, count: 3 })
}

#[test]
fn shouldPassTypeWhenANamesakeHoldsTheBlock() {
    let expected = Vec::<String>::new();
    let result = said(&[
        ("src/main/a.rs", &namesake()),
        ("src/main/b.rs", &namesake()),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportInterfaceWhenItHasSixMethods() {
    let expected = vec!["INT-1 src/main/a.rs".to_string()];
    let result = production(
        "trait Held {\n    fn a0(); fn b0(); fn c0(); fn d0(); fn e0();\n    fn f0() {}\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassInterfaceWhenItHasFiveMethods() {
    let expected = Vec::<String>::new();
    let result = production(
        "trait Kept {\n    type Item;\n    const LIMIT: u8;\n    fn a0(); fn b0(); fn c0(); fn d0(); fn e0();\n}\n",
    );
    assert_eq!(result, expected);
}

fn same() -> String {
    format!("struct Same;\n{}", three("impl Same"))
}

fn under(system: &str) -> String {
    let condition = format!("#[cfg({system})]\n");
    condition.clone() + &same().replace("impl", &(condition.clone() + "impl"))
}

#[test]
fn shouldPassTypeWhenItsNamesakeIsInAnotherModule() {
    let expected = 0;
    let result = production(&format!(
        "mod first {{\n{}}}\nmod second {{\n{}}}\n",
        same(),
        same()
    ))
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTypeWhenItsNamesakeIsUnderAnotherCondition() {
    let expected = 0;
    let result = production(&(under("unix") + &under("windows"))).len();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTypeWhenTheBlocksImplementGenericTraits() {
    let expected = 0;
    let result =
        production(&(three("impl<Value> One for Value") + &three("impl<Value> Two for Value")))
            .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTypeWhenTheBlocksExtendAPrimitive() {
    let expected = 0;
    let result = production(&(three("impl One for u8") + &three("impl Two for u8"))).len();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTypeWhenABlockExtendsAForeignNamesake() {
    let expected = 0;
    let result =
        production(&(same().replace("Same", "Path") + &three("impl Mine for std::path::Path")))
            .len();
    assert_eq!(result, expected);
}

fn split_over_modules() -> String {
    let near = three("impl Held");
    let far = three("impl super::Held");
    format!("struct Held;\n{near}mod more {{\n{far}}}\n")
}

#[test]
fn shouldReportTypeWhenABlockInAnotherModuleAddsToIt() {
    let expected = 1;
    let result = production(&split_over_modules()).len();
    assert_eq!(result, expected);
}
