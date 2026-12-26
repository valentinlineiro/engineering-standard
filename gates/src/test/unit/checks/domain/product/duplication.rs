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
fn shouldReportCopyWhenItHoldsAHundredTokens() {
    let expected = (0, 1);
    let (short, long) = (run(99), run(100));
    let result = (
        twice(Runs {
            first: &short,
            second: &short,
        })
        .len(),
        twice(Runs {
            first: &long,
            second: &long,
        })
        .len(),
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportCopyWhenOnlyValuesDiffer() {
    let expected = 1;
    let written = |value: &str| format!("x!({} b = {value};);", run(96));
    let result = twice(Runs {
        first: &written("\"one\""),
        second: &written("2.5"),
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCopyWhenNamesDiffer() {
    let expected = 0;
    let written = |name: &str| format!("{}{name};{}", run(60), run(60).replace('a', "c"));
    let result = twice(Runs {
        first: &written("one"),
        second: &written("two"),
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportCopyWhenCommentsAndLayoutDiffer() {
    let expected = 1;
    let other = run(120).replace(';', "; // said\n");
    let result = twice(Runs {
        first: &run(120),
        second: &other,
    })
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldNameBothPlacesWhenCopyIsInAnotherUnit() {
    let expected = vec!["line 1: 124 tokens repeat src/main/a.rs line 1".to_string()];
    let text = format!("fn one() {{\n{}\n}}\n", run(120));
    let other = text.replace("one", "two");
    let result = said(&[("src/main/a.rs", &text), ("src/main/b.rs", &other)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldBoundFindingsWhenRowsAreAllEqual() {
    let expected = true;
    let rows = "x(1);\n".repeat(80);
    let result = (1..=2).contains(
        &twice(Runs {
            first: &rows,
            second: "",
        })
        .len(),
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldPassCopyWhenLifetimesCountOnce() {
    let expected = 0;
    let statements: String = (0..11).map(|at| format!("g{at}::<'a>(b);")).collect();
    let result = twice(Runs {
        first: &statements,
        second: &statements,
    })
    .len();
    assert_eq!(result, expected);
}
