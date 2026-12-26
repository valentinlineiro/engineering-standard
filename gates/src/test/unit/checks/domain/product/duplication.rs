use super::product;
use gate::checks::domain::product::duplication;

fn said(files: &[(&str, &str)]) -> Vec<String> {
    let violations = duplication(&product(files)).violations.into_iter();
    violations.map(|found| found.message).collect()
}

/// A statement list of exactly this many tokens: each `aN ;` is two.
fn run(tokens: usize) -> String {
    let statements: String = (0..tokens / 2).map(|at| format!("a{at};")).collect();
    statements + &"z".repeat(tokens % 2)
}

struct Runs<'held> {
    first: &'held str,
    second: &'held str,
}

/// The two runs between names that differ, so a copy starts and ends with them.
fn twice(runs: Runs<'_>) -> Vec<String> {
    let Runs { first, second } = runs;
    let text = format!("fn one() {{ p\n{first}\nq\n{second}\nr }}\n");
    said(&[("src/main/a.rs", &text)])
}

#[test]
fn shouldPassCopyWhenItHoldsNinetyNineTokens() {
    let expected = 0;
    let result = twice(Runs {
        first: &run(99),
        second: &run(99),
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportCopyWhenItHoldsAHundredTokens() {
    let expected = 1;
    let result = twice(Runs {
        first: &run(100),
        second: &run(100),
    })
    .len();
    assert_eq!(result, expected);
}

fn valued(value: &str) -> String {
    format!("x!({} b = {value};);", run(96))
}

#[test]
fn shouldReportCopyWhenOnlyValuesDiffer() {
    let expected = 1;
    let result = twice(Runs {
        first: &valued("\"one\""),
        second: &valued("2.5"),
    })
    .len();
    assert_eq!(result, expected);
}

fn named(name: &str) -> String {
    format!("{}{name};{}", run(60), run(60).replace('a', "c"))
}

#[test]
fn shouldPassCopyWhenNamesDiffer() {
    let expected = 0;
    let result = twice(Runs {
        first: &named("one"),
        second: &named("two"),
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportCopyWhenCommentsAndLayoutDiffer() {
    let expected = 1;
    let result = twice(Runs {
        first: &run(120),
        second: &run(120).replace(';', "; // said\n"),
    })
    .len();
    assert_eq!(result, expected);
}

fn framed(name: &str) -> String {
    format!("fn {name}() {{\n{}\n}}\n", run(120))
}

#[test]
fn shouldNameBothPlacesWhenCopyIsInAnotherUnit() {
    let expected = vec!["line 1: 124 tokens repeat src/main/a.rs line 1".to_string()];
    let result = said(&[
        ("src/main/a.rs", &framed("one")),
        ("src/main/b.rs", &framed("two")),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldBoundFindingsWhenRowsAreAllEqual() {
    let expected = true;
    let result = twice(Runs {
        first: &"x(1);\n".repeat(80),
        second: "",
    })
    .len()
    .checked_sub(1)
    .is_some_and(|extra| extra < 2);
    assert_eq!(result, expected);
}

fn lifetimes() -> String {
    (0..11).map(|at| format!("g{at}::<'a>(b);")).collect()
}

#[test]
fn shouldPassCopyWhenLifetimesCountOnce() {
    let expected = 0;
    let result = twice(Runs {
        first: &lifetimes(),
        second: &lifetimes(),
    })
    .len();
    assert_eq!(result, expected);
}
