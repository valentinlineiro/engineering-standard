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
fn shouldReportLengthWhenFunctionPassesTwentyLines() {
    let expected = (
        Vec::<String>::new(),
        vec!["line 1: is 21 lines".to_string()],
    );
    let result = (one(&long(20)), one(&long(21)));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportComplexityWhenItPassesTen() {
    let decided = |count: usize| format!("fn a() {{ b({}); }}\n", "c && ".repeat(count) + "d");
    let expected = (
        Vec::<String>::new(),
        vec!["line 1: has complexity 11".to_string()],
    );
    let result = (one(&decided(9)), one(&decided(10)));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNestingWhenItPassesTwo() {
    let expected = (
        Vec::<String>::new(),
        vec!["line 1: nests 3 deep".to_string()],
    );
    let two = "fn a() { if b { if c {} } else if d { if e {} } }\n";
    let three = "fn a() { if b { each(|| if c { if d {} }) } }\n";
    let result = (one(two), one(three));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportParametersWhenThereAreTwo() {
    let expected = vec!["line 1: takes 2 parameters".to_string(); 4];
    let written = [
        "fn a(b: u8, c: u8) {}\n",
        "fn a() { let f = |b, c| 1; }\n",
        "trait A {\n    fn b(&self);\n}\nimpl A for C { fn b(&self, d: u8, e: u8) {} }\n",
        "fn sort_by() {}\nfn a() { v.sort_by(|b, c| 1); }\n",
    ];
    let found = written.iter().map(|text| one(text));
    let result: Vec<String> = found
        .flatten()
        .map(|found| {
            found
                .replace("line 4", "line 1")
                .replace("line 2", "line 1")
        })
        .collect();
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
