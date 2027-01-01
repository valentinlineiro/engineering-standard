use super::product;
use gate::checks::domain::change::{Outcome, Target};
use gate::checks::domain::product::{Written, unrun};

/// An outcome of the product at the root, from `<level> <name>`.
fn outcome(ran: &&str) -> Outcome {
    let (level, name) = ran.split_once(' ').expect("a level and a name");
    let test = Target {
        product: String::new(),
        level: level.to_string(),
        name: name.to_string(),
    };
    Outcome {
        test,
        passed: true,
        asserted: false,
    }
}

struct Judged<'held> {
    path: &'held str,
    text: &'held str,
    ran: &'held [&'held str],
}

fn reported(judged: Judged<'_>) -> Vec<String> {
    let Judged { path, text, ran } = judged;
    let units = product(&[(path, text)]);
    let outcomes: Vec<Outcome> = ran.iter().map(outcome).collect();
    let written = Written {
        units: &units,
        ran: &outcomes,
    };
    told(written)
}

fn told(written: Written<'_>) -> Vec<String> {
    let found = unrun(written).violations.into_iter();
    found
        .map(|found| format!("{} {}", found.path, found.message))
        .collect()
}

const ONE: &str = "#[test]\nfn shouldAWhenB() {}\n";

#[test]
fn shouldNameTheTestWhenOnlyAnotherLevelOrModuleRanItsTitle() {
    let expected = vec!["src/test/unit/a.rs shouldAWhenB did not run".to_string()];
    let result = reported(Judged {
        path: "src/test/unit/a.rs",
        text: ONE,
        ran: &["it a/shouldAWhenB", "unit b/shouldAWhenB", "unit a/other"],
    });
    assert_eq!(result, expected);
}

const FORMS: &str = "#[test]\nfn shouldAWhenB() {}\nmod t {\n    #[test]\n    fn shouldCWhenD() {}\n}\n#[rstest]\nfn shouldEWhenF() {}\n#[test]\nfn r#shouldGWhenH() {}\n";

#[test]
fn shouldPassWhenEveryFormOfATestRan() {
    let expected = Vec::<String>::new();
    let result = reported(Judged {
        path: "src/test/it/a/b.rs",
        text: FORMS,
        ran: &[
            "it a/b/shouldAWhenB",
            "it a/b/t/shouldCWhenD",
            "it a/b/shouldEWhenF/case_1",
            "it a/b/shouldGWhenH",
        ],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWhenTheFileIsTheRootOfItsLevel() {
    let expected = Vec::<String>::new();
    let result = reported(Judged {
        path: "src/test/unit/main.rs",
        text: ONE,
        ran: &["unit shouldAWhenB"],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWhenTheTestIsOfALevelThatDoesNotRunOnEveryChange() {
    let expected = Vec::<String>::new();
    let result = reported(Judged {
        path: "src/test/e2e/a.rs",
        text: ONE,
        ran: &[],
    });
    assert_eq!(result, expected);
}

const UNNAMED: &str = "proptest! {}\n";

#[test]
fn shouldNameTheFileWhenNoTestOfAMacroRan() {
    let expected = vec!["src/test/unit/a.rs a test made by a macro did not run".to_string()];
    let result = reported(Judged {
        path: "src/test/unit/a.rs",
        text: UNNAMED,
        ran: &["unit b/x"],
    });
    assert_eq!(result, expected);
}

/// What is reported of a file whose title only a module inside it ran.
fn shadowed() -> Vec<String> {
    let units = product(&[
        (
            "src/test/unit/a.rs",
            "mod b;\n#[test]\nfn shouldAWhenB() {}\n",
        ),
        ("src/test/unit/a/b.rs", ONE),
    ]);
    let outcomes = [outcome(&"unit a/b/shouldAWhenB")];
    told(Written {
        units: &units,
        ran: &outcomes,
    })
}

#[test]
fn shouldNameTheTestWhenOnlyAModuleInsideItsOwnRanItsTitle() {
    let expected = vec!["src/test/unit/a.rs shouldAWhenB did not run".to_string()];
    let result = shadowed();
    assert_eq!(result, expected);
}

const CASED: &str = "#[test_case(1)]\n#[test_case(2)]\nfn shouldAWhenB(a: u8) {}\n";

#[test]
fn shouldNameATestOnceWhenItHasSeveralCases() {
    let expected = vec!["src/test/unit/a.rs shouldAWhenB did not run".to_string()];
    let result = reported(Judged {
        path: "src/test/unit/a.rs",
        text: CASED,
        ran: &[],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldPassWhenTheTestThatDidNotRunIsAFuzzTest() {
    let expected = Vec::<String>::new();
    let result = reported(Judged {
        path: "src/test/fuzz/a.rs",
        text: ONE,
        ran: &[],
    });
    assert_eq!(result, expected);
}
