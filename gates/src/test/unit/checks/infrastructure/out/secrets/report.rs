use gate::checks::domain::secrets::Leak;
use gate::checks::domain::shared::ReadError;
use gate::checks::infrastructure::out::secrets::report::leaks;

const COMPLETE: &str = r#"{"state": "complete"}"#;

fn report(findings: &str) -> String {
    format!(r#"{{"findings": {findings}, "scan": {COMPLETE}}}"#)
}

fn leak(place: [Option<&str>; 2]) -> Leak {
    let [path, commit] = place.map(|part| part.map(str::to_string));
    Leak {
        kind: "github-pat".to_string(),
        path,
        commit,
        fingerprint: "ab".to_string(),
    }
}

fn refusal(what: &str) -> Result<Vec<Leak>, ReadError> {
    Err(ReadError {
        message: format!("the report of the secret scanner {what}"),
    })
}

#[test]
fn shouldReadPlaceWhenFindingIsInHistory() {
    let expected = Ok(vec![leak([Some("a.rs"), Some("0123")])]);
    let finding = r#"[{"rule_id": "github-pat", "match": {"fingerprint": "ab"},
        "location": {"path": "a.rs"}, "attributes": {"git.sha": "0123"}}]"#;
    let result = leaks(&report(finding));
    assert_eq!(result, expected);
}

#[test]
fn shouldDropLeadingDotWhenPathHasOne() {
    let expected = Ok(vec![leak([Some("a.rs"), None])]);
    let finding = r#"[{"rule_id": "github-pat", "match": {"fingerprint": "ab"},
        "location": {"path": "./a.rs"}}]"#;
    let result = leaks(&report(finding));
    assert_eq!(result, expected);
}

#[test]
fn shouldReadNoPathWhenFindingIsInAMessage() {
    let expected = Ok(vec![leak([None, Some("0123")])]);
    let finding = r#"[{"rule_id": "github-pat", "match": {"fingerprint": "ab"},
        "location": {}, "attributes": {"git.sha": "0123"}}]"#;
    let result = leaks(&report(finding));
    assert_eq!(result, expected);
}

#[test]
fn shouldReadNothingWhenFindingsAreNull() {
    let expected = Ok(vec![]);
    let result = leaks(&report("null"));
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseReportWhenAFindingHasNoFingerprint() {
    let expected = refusal("has a finding without its rule or fingerprint");
    let result = leaks(&report(r#"[{"rule_id": "github-pat"}]"#));
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseReportWhenFindingsAreNotAList() {
    let expected = refusal("has findings that are not a list");
    let result = leaks(&report("3"));
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseReportWhenScanIsIncomplete() {
    let expected = refusal("is not of a complete scan");
    let result = leaks(r#"{"findings": [], "scan": {"state": "incomplete"}}"#);
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseReportWhenItHasNoScan() {
    let expected = refusal("is not of a complete scan");
    let result = leaks(r#"{"findings": []}"#);
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseReportWhenItIsNotJson() {
    let expected = refusal("is not JSON");
    let result = leaks("leaks found: 1");
    assert_eq!(result, expected);
}
