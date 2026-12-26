use super::{CODE, product};
use gate::checks::domain::product::{Formatting, format};

struct Formatted<'held> {
    text: &'held str,
    unformatted: &'held [&'held str],
}

fn faults(found: Formatted<'_>) -> Vec<String> {
    let Formatted { text, unformatted } = found;
    let units = product(&[("src/a.rs", text)]);
    let unformatted: Vec<String> = unformatted.iter().map(|path| path.to_string()).collect();
    let report = format(Formatting {
        units: &units,
        unformatted: &unformatted,
    });
    let violations = report.violations.into_iter();
    violations.map(|violation| violation.message).collect()
}

#[test]
fn shouldReportNothingWhenUnitHas200Lines() {
    let expected: Vec<String> = Vec::new();
    let result = faults(Formatted {
        text: &"\n".repeat(200),
        unformatted: &[],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLengthWhenUnitHas201Lines() {
    let expected = vec!["201 lines, over 200".to_string()];
    let result = faults(Formatted {
        text: &"\n".repeat(201),
        unformatted: &[],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenTheFormatterWouldChangeIt() {
    let expected = vec!["not formatted".to_string()];
    let result = faults(Formatted {
        text: CODE,
        unformatted: &["src/a.rs"],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenItSilencesTheFormatter() {
    let expected = vec!["formatting suppressed".to_string()];
    let result = faults(Formatted {
        text: "#[rustfmt::skip]\nfn a(){}\n",
        unformatted: &[],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenTheFormatterIsSilencedByCondition() {
    let expected = vec!["formatting suppressed".to_string()];
    let result = faults(Formatted {
        text: "#[cfg_attr(\n    all(),\n    rustfmt::skip\n)]\nfn a(){}\n",
        unformatted: &[],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenTheFormatterIsSilencedOnAMatchArm() {
    let expected = vec!["formatting suppressed".to_string()];
    let result = faults(Formatted {
        text: "fn a() {\n    match 1 { #[rustfmt::skip] _ => () }\n}\n",
        unformatted: &[],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnitWhenItDoesNotParse() {
    let expected = vec!["does not parse".to_string()];
    let result = faults(Formatted {
        text: "fn {\n",
        unformatted: &[],
    });
    assert_eq!(result, expected);
}
