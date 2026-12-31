use gate::checks::application::parser::Parser;
use gate::checks::domain::product::Wiring;
use gate::checks::infrastructure::out::language::Rust;

fn wiring(text: &str) -> Wiring {
    let language = Rust;
    language.facts(text).expect("facts").declared.wiring
}

fn contracts(text: &str) -> Vec<String> {
    let found = wiring(text).offered.contracts.into_iter();
    found.map(|mark| mark.text).collect()
}

fn passed(text: &str) -> Vec<String> {
    let found = wiring(text).reach.passed.into_iter();
    found.map(|mark| mark.text).collect()
}

#[test]
fn shouldListContractWhenItIsPublicAndCallable() {
    let expected = vec!["A", "C", "D", "E"];
    let result = contracts(
        "pub trait A {}\ntrait B {}\npub(super) struct C {\n    judge: fn(u8),\n}\npub enum D {\n    Held(Box<dyn Fn()>),\n}\npub type E = fn() -> u8;\npub struct F {\n    size: u8,\n}\nstruct G {\n    judge: fn(),\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldListExportsWhenTheUnitDeclaresThem() {
    let expected = vec!["Held".to_string(), "run".to_string()];
    let result =
        wiring("pub struct Held;\npub fn run() {}\nimpl Held {\n    fn set(&self) {}\n}\n")
            .offered
            .exports;
    assert_eq!(result, expected);
}

#[test]
fn shouldListBodiesWhenTheUnitHoldsFunctions() {
    let expected = vec![2, 4];
    let result = wiring("pub struct Held;\nfn run() {}\nimpl Held {\n    fn set(&self) {}\n}\n")
        .offered
        .bodies;
    assert_eq!(result, expected);
}

#[test]
fn shouldListImplementationWhenABlockImplementsATrait() {
    let expected = vec![("Changes".to_string(), "Git".to_string(), 1)];
    let result: Vec<(String, String, usize)> = wiring("impl a::Changes for Git {}\nimpl Git {}\n")
        .implementations
        .into_iter()
        .map(|found| (found.contract, found.adapter, found.line))
        .collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldListNameWhenItIsBuiltInAnArgument() {
    let expected = 1;
    let result = passed("fn set() {\n    run(Box::new(Git::new()));\n}\n")
        .into_iter()
        .filter(|name| name == "Git")
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldListNameWhenItIsBoundToAnArgument() {
    let expected = 1;
    let result = passed("fn set() {\n    let held = Git {};\n    run(held);\n}\n")
        .into_iter()
        .filter(|name| name == "Git")
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldListNameWhenItIsInAMacroArgument() {
    let expected = 1;
    let result = passed("fn set() {\n    check!(run(Git));\n}\n")
        .into_iter()
        .filter(|name| name == "Git")
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldListNameWhenItIsClonedIntoAnArgument() {
    let expected = 1;
    let result = passed("fn set() {\n    let held = Git::new();\n    run(held.clone());\n}\n")
        .into_iter()
        .filter(|name| name == "Git")
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldLeaveNameWhenItOnlyReceivesACall() {
    let expected = vec!["text".to_string()];
    let result = passed("fn set() {\n    let held = Git::new();\n    run(held.facts(text));\n}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldListWhatATestNamesWhenItHasABody() {
    let expected = vec![("shouldAWhenB".to_string(), true)];
    let result: Vec<(String, bool)> =
        wiring("#[test]\nfn shouldAWhenB() {\n    check!(Held::new());\n}\nfn set() {}\n")
            .tests
            .into_iter()
            .map(|found| (found.title, found.named.contains(&"Held".to_string())))
            .collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldListNameWhenItsOwnBlockBindsIt() {
    let expected = 1;
    let result = passed("fn a() {\n    let held = Git;\n    run(held);\n}\nfn b() {\n    let held = Held;\n    run(held);\n}\n").into_iter().filter(|name| name == "Git").count();
    assert_eq!(result, expected);
}

#[test]
fn shouldLeaveNameWhenAnotherBlockBindsIt() {
    let expected = 0;
    let result = passed("fn a() {\n    let held = Held;\n    run(held);\n}\nfn b() {\n    let held = Git;\n    run(Held);\n}\n").into_iter().filter(|name| name == "Git").count();
    assert_eq!(result, expected);
}

#[test]
fn shouldListNameWhenItsBindingIsChained() {
    let expected = 1;
    let result =
        passed("fn a() {\n    let held = Git;\n    let other = held;\n    run(other);\n}\n")
            .into_iter()
            .filter(|name| name == "Git")
            .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldListNameWhenATupleBindsIt() {
    let expected = 1;
    let result = passed("fn a() {\n    let (held, size) = (Git, 1);\n    run(held);\n}\n")
        .into_iter()
        .filter(|name| name == "Git")
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldLeaveNameWhenItsResultIsWrapped() {
    let expected = 0;
    let result = passed("fn a() {\n    let result = Some(Git::new().get());\n}\n")
        .into_iter()
        .filter(|name| name == "Git")
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldLeaveNameWhenAClosureReadsItsResult() {
    let expected = 0;
    let result = passed("fn a() {\n    list.map(|x| Git::new().get(x));\n}\n")
        .into_iter()
        .filter(|name| name == "Git")
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldLeaveNameWhenItIsOnlyWrappedAndKept() {
    let expected = 0;
    let result = passed("fn a() {\n    let expected = Ok(Git);\n}\n")
        .into_iter()
        .filter(|name| name == "Git")
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldLeaveNameWhenATurbofishReadsItsResult() {
    let expected = 0;
    let result = passed("fn a() {\n    run(Git::new().get::<u8>());\n}\n")
        .into_iter()
        .filter(|name| name == "Git")
        .count();
    assert_eq!(result, expected);
}

#[test]
fn shouldListContractWhenAFieldIsCallableAndSeenOutsideTheUnit() {
    let expected = vec!["A", "C"];
    let result = contracts(
        "pub union A {\n    judge: fn(),\n}\npub(self) trait B {}\npub struct C {\n    judge: Option<Box<dyn Fn()>>,\n}\npub struct D {\n    kind: PhantomData<fn() -> u8>,\n}\n",
    );
    assert_eq!(result, expected);
}
