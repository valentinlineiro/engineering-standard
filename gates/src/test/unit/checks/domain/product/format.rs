use super::{CODE, product};
use gate::checks::domain::product::format;

fn faults(found: (&str, &[&str])) -> Vec<String> {
    let units = product(&[("src/a.rs", found.0)]);
    let unformatted: Vec<String> = found.1.iter().map(|path| path.to_string()).collect();
    let report = format((&units, &unformatted));
    let violations = report.violations.into_iter();
    violations.map(|violation| violation.message).collect()
}

#[test]
fn shouldReportNothingWhenUnitHas200Lines() {
    let expected: Vec<String> = Vec::new();
    let result = faults((&"\n".repeat(200), &[]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLengthWhenUnitHas201Lines() {
    let expected = vec!["201 lines, over 200".to_string()];
    let result = faults((&"\n".repeat(201), &[]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenTheFormatterWouldChangeIt() {
    let expected = vec!["not formatted".to_string()];
    let result = faults((CODE, &["src/a.rs"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenItSilencesTheFormatter() {
    let expected = vec!["formatting suppressed".to_string()];
    let result = faults(("#[rustfmt::skip]\nfn a(){}\n", &[]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenTheFormatterIsSilencedOutOfSight() {
    let silenced = [
        "#[cfg_attr(\n    all(),\n    rustfmt::skip\n)]\nfn a(){}\n",
        "fn a() {\n    match 1 { #[rustfmt::skip] _ => () }\n}\n",
    ];
    let expected = vec![vec!["formatting suppressed".to_string()]; 2];
    let result: Vec<Vec<String>> = silenced.iter().map(|text| faults((text, &[]))).collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenItDoesNotParse() {
    let expected = vec!["does not parse".to_string()];
    let result = faults(("fn {\n", &[]));
    assert_eq!(result, expected);
}
