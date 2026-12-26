use super::product;
use gate::checks::domain::product::isolation;

const PORT: (&str, &str) = ("src/main/a/application/port.rs", "pub trait Port {}\n");
const REAL: (&str, &str) = (
    "src/main/a/infrastructure/out/b/git.rs",
    "pub struct Git;\nimpl Port for Git {}\n",
);
const FAKE: (&str, &str) = (
    "src/main/a/infrastructure/out/b/fakes/held.rs",
    "pub struct Held;\nimpl Port for Held {}\n",
);
const USE_CASE: (&str, &str) = ("src/main/a/application/run.rs", "pub struct Run;\n");

struct Tested<'held> {
    path: &'held str,
    text: &'held str,
}

fn found(tested: Tested<'_>) -> usize {
    let files = [PORT, REAL, FAKE, USE_CASE, (tested.path, tested.text)];
    isolation(&product(&files)).violations.len()
}

fn unit(text: &str) -> usize {
    let path = "src/test/unit/a/other.rs";
    found(Tested { path, text })
}

fn mirrored(text: &str) -> usize {
    let path = "src/test/unit/a/application/run.rs";
    found(Tested { path, text })
}

#[test]
fn shouldReportAdapterWhenItIsBuiltInAnArgument() {
    let expected = 1;
    let result = unit("fn set() {\n    run(Box::new(Git));\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportAdapterWhenItIsBoundToAnArgument() {
    let expected = 1;
    let result = unit("fn set() {\n    let held = Git {};\n    run(held);\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassAdapterWhenItIsAFake() {
    let expected = 0;
    let result = unit("fn set() {\n    run(Box::new(Held));\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassAdapterWhenItIsOnlyCalled() {
    let expected = 0;
    let result = unit("fn set() {\n    let held = Git;\n    held.facts();\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportDoubleWhenItIsImplementedOutsideDoubles() {
    let expected = 1;
    let result = unit("struct Silent;\nimpl Port for Silent {}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassDoubleWhenItIsImplementedInDoubles() {
    let expected = 0;
    let result = found(Tested {
        path: "src/test/doubles/port.rs",
        text: "struct Silent;\nimpl Port for Silent {}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTestWhenItDoesNotCallItsUseCase() {
    let expected = 1;
    let result = mirrored("#[test]\nfn shouldAWhenB() {\n    run();\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassTestWhenItCallsItsUseCase() {
    let expected = 0;
    let result = mirrored("#[test]\nfn shouldAWhenB() {\n    Run.set();\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldPassAdapterWhenItIsAWrapperOfTheLanguage() {
    let expected = 0;
    let result = isolation(&product(&[
        PORT,
        REAL,
        FAKE,
        (
            "src/main/a/infrastructure/out/b/boxed.rs",
            "impl Port for Box<Git> {}\n",
        ),
        (
            "src/test/unit/a/other.rs",
            "fn set() {\n    run(Box::new(Held));\n}\n",
        ),
    ]))
    .violations
    .len();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportAdapterWhenItsFakesFolderIsNotAnOutRole() {
    let expected = 1;
    let result = isolation(&product(&[
        PORT,
        (
            "src/main/a/infrastructure/in/b/fakes/c.rs",
            "pub struct Other;\nimpl Port for Other {}\n",
        ),
        (
            "src/test/unit/a/other.rs",
            "fn set() {\n    run(Other);\n}\n",
        ),
    ]))
    .violations
    .len();
    assert_eq!(result, expected);
}
