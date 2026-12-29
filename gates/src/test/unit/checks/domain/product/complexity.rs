use super::product;
use gate::checks::domain::product::complexity;

/// The line and fault of each finding on these units.
fn said(files: &[(&str, &str)]) -> Vec<String> {
    let violations = complexity(&product(files)).violations.into_iter();
    violations.map(|found| found.message).collect()
}

fn one(text: &str) -> Vec<String> {
    said(&[("src/main/a.rs", text)])
}

fn long(lines: usize) -> String {
    format!("fn a() {{\n{}}}\n", "    b();\n".repeat(lines - 2))
}

#[test]
fn shouldPassLengthWhenFunctionHasTwentyLines() {
    let expected = Vec::<String>::new();
    let result = one(&long(20));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLengthWhenFunctionPassesTwentyLines() {
    let expected = vec!["line 1: is 21 lines".to_string()];
    let result = one(&long(21));
    assert_eq!(result, expected);
}

fn decided(count: usize) -> String {
    format!("fn a() {{ b({}); }}\n", "c && ".repeat(count) + "d")
}

#[test]
fn shouldPassComplexityWhenItIsTen() {
    let expected = Vec::<String>::new();
    let result = one(&decided(9));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportComplexityWhenItPassesTen() {
    let expected = vec!["line 1: has complexity 11".to_string()];
    let result = one(&decided(10));
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNestingWhenItIsTwo() {
    let expected = Vec::<String>::new();
    let result = one("fn a() { if b { if c {} } else if d { if e {} } }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNestingWhenItPassesTwo() {
    let expected = vec!["line 1: nests 3 deep".to_string()];
    let result = one("fn a() { if b { each(|| if c { if d {} }) } }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParametersWhenAFunctionTakesTwo() {
    let expected = vec!["line 1: takes 2 parameters".to_string()];
    let result = one("fn a(b: u8, c: u8) {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParametersWhenAClosureTakesTwo() {
    let expected = vec!["line 1: takes 2 parameters".to_string()];
    let result = one("fn a() { let f = |b, c| 1; }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParametersWhenAMethodOfAnOwnTraitTakesTwo() {
    let expected = vec!["line 4: takes 2 parameters".to_string()];
    let result =
        one("trait A {\n    fn b(&self);\n}\nimpl A for C { fn b(&self, d: u8, e: u8) {} }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParametersWhenTheRepoDeclaresWhatTakesTheClosure() {
    let expected = vec!["line 2: takes 2 parameters".to_string()];
    let result = one("fn sort_by() {}\nfn a() { v.sort_by(|b, c| 1); }\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParametersWhenSignatureIsImposed() {
    let expected = Vec::<String>::new();
    let result = one("fn a() { v.sort_by(|b, c| 1); }\n\
                      impl Ord for D {\n    fn max(b: u8, c: u8) {}\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportFunctionWhenItIsATest() {
    let expected = vec!["line 1: takes 2 parameters".to_string()];
    let result = said(&[("src/test/unit/a.rs", "fn a(b: u8, c: u8) {}\n")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportClosureWhenATupleStructTakesIt() {
    let expected = 1;
    let result = one("struct Held<F>(F);\nfn a() { Held(|b, c| 1); }\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportClosureWhenAVariantTakesIt() {
    let expected = 1;
    let result = one("enum E<F> { V(F) }\nfn a() { E::V(|b, c| 1); }\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportClosureWhenALocalTakesIt() {
    let expected = 1;
    let result = one("fn a() { let run = |d| d; run(|b, c| 1); }\n").len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParametersWhenAnotherProductDeclaresTheSignature() {
    let expected = 2;
    let result = said(&[
        ("a/Cargo.toml", "edition = \"2024\"\n"),
        (
            "a/src/main/a.rs",
            "pub trait Own { fn go(&self, a: u8); }\npub fn apply(f: u8) {}\n",
        ),
        ("b/Cargo.toml", "edition = \"2024\"\n"),
        (
            "b/src/main/b.rs",
            "impl a::Own for X {\n    fn go(&self, a: u8, b: u8) {}\n}\n\
                 fn x() { a::apply(|a, b| a); }\n",
        ),
    ])
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassParametersWhenClosureIsBorrowedOrWrapped() {
    let expected = Vec::<String>::new();
    let result = one(
        "fn a() {\n    v.sort_by(&mut |b, c| 1);\n    v.sort_by(&|b, c| 1);\n    \
                      v.sort_by((|b, c| 1));\n    v.sort_by({ |b, c| 1 });\n}\n\
                      impl fmt::Own for D {\n    fn go(a: u8, b: u8);\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNestingWhenNoFunctionIsAround() {
    let expected = vec!["line 2: nests 3 deep".to_string()];
    let result = one("const A: u8 = {\n    while b { if c { loop {} } }\n    0\n};\n");
    assert_eq!(result, expected);
}
