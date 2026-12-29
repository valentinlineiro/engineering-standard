use serde_json::Value;

use crate::checks::domain::secrets::Leak;
use crate::checks::domain::shared::ReadError;

/// The findings of a report of a complete scan.
pub fn leaks(json: &str) -> Result<Vec<Leak>, ReadError> {
    let report = parsed(json)?;
    if report["scan"]["state"] != "complete" {
        return Err(refused("is not of a complete scan"));
    }
    match &report["findings"] {
        Value::Null => Ok(Vec::new()),
        Value::Array(findings) => findings.iter().map(leak).collect(),
        _ => Err(refused("has findings that are not a list")),
    }
}

fn parsed(json: &str) -> Result<Value, ReadError> {
    serde_json::from_str(json).map_err(|_| refused("is not JSON"))
}

fn leak(finding: &Value) -> Result<Leak, ReadError> {
    let kind = finding["rule_id"].as_str();
    let fingerprint = finding["match"]["fingerprint"].as_str();
    let Some((kind, fingerprint)) = kind.zip(fingerprint) else {
        return Err(refused("has a finding without its rule or fingerprint"));
    };
    let path = finding["location"]["path"].as_str();
    let commit = finding["attributes"]["git.sha"].as_str();
    Ok(Leak {
        kind: kind.to_string(),
        path: path.map(|path| path.trim_start_matches("./").to_string()),
        commit: commit.map(str::to_string),
        fingerprint: fingerprint.to_string(),
    })
}

fn refused(what: &str) -> ReadError {
    ReadError {
        message: format!("the report of the secret scanner {what}"),
    }
}

/// Whether the log says something was left out. The report does not say it.
pub fn left_out(log: &str) -> bool {
    log.contains("skipp")
}
