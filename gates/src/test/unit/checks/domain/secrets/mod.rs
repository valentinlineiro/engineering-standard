use gate::checks::domain::secrets::{Leak, secrets};
use gate::checks::domain::shared::{Report, Violation};

const VALUE: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn leak(path: Option<&str>) -> Leak {
    Leak {
        kind: "github-pat".to_string(),
        path: path.map(str::to_string),
        commit: Some("0123456789ab".to_string()),
        fingerprint: VALUE.to_string(),
    }
}

fn found(violation: [&str; 2]) -> Report {
    let [path, message] = violation;
    Report {
        violations: vec![Violation {
            rule: "SEC-1",
            path: path.to_string(),
            message: message.to_string(),
            subject: VALUE.to_string(),
        }],
    }
}

#[test]
fn shouldNameKindPathAndCommitWhenSecretIsInHistory() {
    let expected = found(["src/a.rs", "github-pat in commit 0123456"]);
    let result = secrets(&[leak(Some("src/a.rs"))]);
    assert_eq!(result, expected);
}

#[test]
fn shouldSayStagedWhenSecretHasNoCommit() {
    let expected = found(["src/a.rs", "github-pat, staged"]);
    let result = secrets(&[Leak {
        commit: None,
        ..leak(Some("src/a.rs"))
    }]);
    assert_eq!(result, expected);
}

#[test]
fn shouldNameCommitMessageWhenSecretHasNoPath() {
    let expected = found(["(commit message)", "github-pat in commit 0123456"]);
    let result = secrets(&[leak(None)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldIgnoreSecretWhenItIsAFixture() {
    let expected = Report { violations: vec![] };
    let result = secrets(&[leak(Some("fixtures/a")), leak(Some("gates/fixtures/a"))]);
    assert_eq!(result, expected);
}
