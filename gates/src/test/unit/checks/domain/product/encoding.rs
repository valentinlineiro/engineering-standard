use super::product;
use gate::checks::domain::product::{Products, encoding};

fn found(text: &str) -> usize {
    let units = product(&[("src/main/a.rs", text)]);
    let (strays, packages) = (Vec::new(), Vec::new());
    let products = Products {
        units,
        strays,
        packages,
    };
    encoding(&products).violations.len()
}

#[test]
fn shouldReportNameWhenItEncodesItsType() {
    let written = [
        "trait IRepository {}\n",
        "fn set() {\n    let m_count = 0;\n}\n",
        "fn set() {\n    let strName = 0;\n}\n",
        "fn set() {\n    let bDone = 0;\n}\n",
        "struct Held {\n    n_rows: u8,\n}\n",
        "fn p_value() {}\n",
    ];
    let expected = vec![1; written.len()];
    let result: Vec<usize> = written.iter().map(|text| found(text)).collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldPassNameWhenItEncodesNothing() {
    let written = [
        "trait Iterator {}\n",
        "trait IOSource {}\n",
        "struct IPhone;\n",
        "fn set(str: u8) {}\n",
        "fn set(name_str: u8) {}\n",
        "fn p99() {}\n",
        "fn number() {}\n",
        "const N_ROWS: u8 = 0;\n",
    ];
    let expected = vec![0; written.len()];
    let result: Vec<usize> = written.iter().map(|text| found(text)).collect();
    assert_eq!(result, expected);
}
