use crate::checks::domain::shared::{Report, Violation, is_fixture};

const RULE: &str = "SEC-1";
const SHORT_COMMIT: usize = 7;
const MESSAGE: &str = "(commit message)";

/// A secret the scanner found. The fingerprint is the SHA-256 of its value.
#[derive(Debug, PartialEq)]
pub struct Leak {
    pub kind: String,
    pub path: Option<String>,
    pub commit: Option<String>,
    pub fingerprint: String,
}

pub fn secrets(leaks: &[Leak]) -> Report {
    let judged = leaks
        .iter()
        .filter(|leak| !leak.path.as_deref().is_some_and(is_fixture));
    Report {
        violations: judged.map(violation).collect(),
    }
}

fn violation(leak: &Leak) -> Violation {
    let place = leak.commit.as_deref().map_or_else(
        || ", staged".to_string(),
        |commit| {
            format!(
                " in commit {}",
                commit.get(..SHORT_COMMIT).unwrap_or(commit)
            )
        },
    );
    Violation {
        rule: RULE,
        path: leak.path.as_deref().unwrap_or(MESSAGE).to_string(),
        message: format!("{}{place}", leak.kind),
        subject: leak.fingerprint.clone(),
    }
}
