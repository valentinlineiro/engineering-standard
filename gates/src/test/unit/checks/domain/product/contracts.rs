use super::product;
use gate::checks::domain::product::contracts;

fn found(files: &[(&str, &str)]) -> usize {
    contracts(&product(files)).violations.len()
}

#[test]
fn shouldReportContractWhenItStandsOutsideTheCore() {
    let paths = [
        "src/main/a/infrastructure/out/b/c.rs",
        "src/main/composition/a/c.rs",
        "src/main/shared/c.rs",
        "src/main/c.rs",
    ];
    let expected = vec![1; paths.len()];
    let result: Vec<usize> = paths
        .iter()
        .map(|path| found(&[(path, "pub trait Port {}\n")]))
        .collect();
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
fn shouldReportBodyWhenTheUnitHoldsAContract() {
    let texts = [
        "pub trait Port {}\nfn set() {}\n",
        "pub trait Port {\n    fn set(&self) {}\n}\n",
        "pub trait Port {}\nstruct Held;\nimpl Held {\n    fn set(&self) {}\n}\n",
    ];
    let expected = vec![1; texts.len()];
    let result: Vec<usize> = texts
        .iter()
        .map(|text| found(&[("src/main/a/application/port.rs", text)]))
        .collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassContractWhenItIsPrivateOrInTheCore() {
    let files = [
        ("src/main/a/infrastructure/out/b/c.rs", "trait Port {}\n"),
        (
            "src/main/a/application/port.rs",
            "pub struct Asked;\npub enum Kind {\n    One,\n}\npub trait Port {\n    fn set(&self);\n}\n",
        ),
        ("src/main/a/domain/b/port.rs", "pub trait Judge {}\n"),
        ("src/test/doubles/c.rs", "pub trait Kept {}\nfn set() {}\n"),
    ];
    let expected = 0;
    let result = found(&files);
    assert_eq!(result, expected);
}
