use gate::checks::application::parser::Parser;
use gate::checks::domain::product::{Function, Imposer};
use gate::checks::infrastructure::out::language::Rust;

fn functions(text: &str) -> Vec<Function> {
    let language = Rust;
    language.facts(text).expect("facts").form.measured.functions
}

/// Lines, complexity, nesting and parameters of each function.
fn sizes(text: &str) -> Vec<(usize, usize, usize, usize)> {
    let found = functions(text).into_iter().map(|found| found.size);
    found
        .map(|size| (size.lines, size.complexity, size.nesting, size.parameters))
        .collect()
}

fn imposers(text: &str) -> Vec<String> {
    let found = functions(text).into_iter().map(|found| found.imposer);
    found
        .map(|imposer| match imposer {
            Some(Imposer::Trait(name)) => format!("trait {name}"),
            Some(Imposer::Callee(name)) => format!("call {name}"),
            None => "none".to_string(),
        })
        .collect()
}

#[test]
fn shouldMeasureEveryLineWhenFunctionHoldsCommentsAndBlanks() {
    let expected = vec![(5, 1, 0, 1)];
    let result = sizes("fn a(x: u8) {\n    // said\n\n    x;\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureDecisionsWhenConditionsAreChained() {
    let expected = vec![(1, 5, 1, 0)];
    let result = sizes("fn a() { if b && c {} else if d || e {} }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureArmsAndGuardsWhenFunctionMatches() {
    let expected = vec![(1, 4, 1, 0)];
    let result = sizes("fn a() { match x { 1 => {} 2 if y => {} _ => {} } }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureDepthWhenConstructsAreNested() {
    let expected = vec![(1, 4, 3, 0)];
    let result = sizes("fn a() { for b in c { if d { while e {} } } }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureDecisionWhenLetHasElse() {
    let expected = vec![(1, 2, 0, 0)];
    let result = sizes("fn a() { let Some(x) = y else { return }; }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureNoDecisionWhenErrorIsPropagated() {
    let expected = vec![(1, 1, 0, 0)];
    let result = sizes("fn a() { b()?; c()?; d()?; }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureClosureApartWhenItDecides() {
    let expected = vec![(1, 1, 1, 0), (1, 2, 0, 1)];
    let result = sizes("fn a() { let f = |x| if x { 1 } else { 2 }; }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureParametersWhenReceiverIsWritten() {
    let expected = vec![1, 1, 0, 2];
    let result: Vec<usize> = sizes(
        "impl A {\n    fn b(&self, x: u8) {}\n    fn c(self: Box<Self>, x: u8) {}\n}\n\
                fn d() { let f = |a, _| 1; }\n",
    )
    .into_iter()
    .map(|size| size.3)
    .collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureCodeWhenMacroCallHoldsIt() {
    let expected = vec![(1, 2, 1, 0)];
    let result = sizes("fn a() { vec![if b { 1 } else { 2 }]; }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldNameImposerWhenSignatureMayComeFromOutside() {
    let expected = vec!["trait Display", "none", "call sort_by", "none"];
    let result = imposers(
        "impl fmt::Display for A {\n    fn fmt(&self, f: &mut F) {}\n}\n\
                fn b() {\n    v.sort_by(|a, b| a);\n    let f = |a, b| a;\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureClosureWhenAMacroCallTakesAString() {
    let expected = 1;
    let result = sizes("fn a() { m!(\"s\", |x, y| x); }\n")
        .iter()
        .filter(|size| size.3 == 2)
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureClosureWhenAMacroArgumentsFollowIt() {
    let expected = 1;
    let result = sizes("fn a() { m!(b, |x, y| x, 1); }\n")
        .iter()
        .filter(|size| size.3 == 2)
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureNoClosureWhenThereIsNone() {
    let expected = 0;
    let result = sizes("fn a() {}\n")
        .iter()
        .filter(|size| size.3 == 2)
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureClosuresWhenAMacroCallTakesTwo() {
    let expected = 2;
    let result = sizes("fn a() { m![b, |x, y| { x }, |z, w| { z }]; }\n")
        .iter()
        .filter(|size| size.3 == 2)
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureFunctionWhenMacroNamesIt() {
    let expected = vec![(1, 1, 0, 2)];
    let result = sizes("macro_rules! m {\n    () => { fn $n(a: u8, b: u8) {} };\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureDepthOnOutermostClosureWhenNoFunctionIsAround() {
    let expected = vec![(1, 3, 3, 0), (1, 2, 0, 0)];
    let result = sizes("static A: B = B::new(|| { for c in d { if e { g(|| while h {}) } } });\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldMeasureDepthOfBlockWhenNoFunctionOrClosureIsAround() {
    let expected = vec![(0, 1, 3, 0)];
    let result = sizes("const A: u8 = {\n    while b { if c { loop {} } }\n    0\n};\n");
    assert_eq!(result, expected);
}
