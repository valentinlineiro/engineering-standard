use super::product;
use gate::checks::domain::product::contracts;

fn found(files: &[(&str, &str)]) -> usize {
    contracts(&product(files)).violations.len()
}

#[test]
fn shouldReportContractWhenItStandsInInfrastructure() {
    let expected = 1;
    let result = found(&[(
        "src/main/a/infrastructure/out/b/c.rs",
        "pub trait Port {}\n",
    )]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportContractWhenItStandsInComposition() {
    let expected = 1;
    let result = found(&[("src/main/composition/a/c.rs", "pub trait Port {}\n")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportContractWhenItStandsInSharedCode() {
    let expected = 1;
    let result = found(&[("src/main/shared/c.rs", "pub trait Port {}\n")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportContractWhenItStandsInTheSourceRoot() {
    let expected = 1;
    let result = found(&[("src/main/c.rs", "pub trait Port {}\n")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportContractWhenInfrastructureImplementsItFromTheDomain() {
    let expected = 1;
    let result = found(&[
        ("src/main/a/domain/b/port.rs", "pub trait Port {}\n"),
        (
            "src/main/a/infrastructure/out/b/c.rs",
            "struct Held;\nimpl Port for Held {}\n",
        ),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBodyWhenAContractStandsBesideAFunction() {
    let expected = 1;
    let result = found(&[(
        "src/main/a/application/port.rs",
        "pub trait Port {}\nfn set() {}\n",
    )]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBodyWhenAContractStandsBesideADefaultMethod() {
    let expected = 1;
    let result = found(&[(
        "src/main/a/application/port.rs",
        "pub trait Port {\n    fn set(&self) {}\n}\n",
    )]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportBodyWhenAContractStandsBesideAnImplementation() {
    let expected = 1;
    let result = found(&[(
        "src/main/a/application/port.rs",
        "pub trait Port {}\nstruct Held;\nimpl Held {\n    fn set(&self) {}\n}\n",
    )]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPassContractWhenItIsPrivateOrInTheCore() {
    let expected = 0;
    let result = found(&[
        ("src/main/a/infrastructure/out/b/c.rs", "trait Port {}\n"),
        (
            "src/main/a/application/port.rs",
            "pub struct Asked;\npub enum Kind {\n    One,\n}\npub trait Port {\n    fn set(&self);\n}\n",
        ),
        ("src/main/a/domain/b/port.rs", "pub trait Judge {}\n"),
        ("src/test/doubles/c.rs", "pub trait Kept {}\nfn set() {}\n"),
    ]);
    assert_eq!(result, expected);
}
