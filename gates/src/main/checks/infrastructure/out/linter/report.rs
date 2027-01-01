//! What Cargo reports, one JSON message a line.

use crate::checks::domain::product::{Discarded, Mark};
use crate::checks::domain::shared::{ReadError, unreadable};
use serde_json::Value;

const DISALLOWED: &str = "clippy::disallowed_methods";
const UNBOUND: &str = "clippy::let_underscore_must_use";
const UNUSED: &str = "unused_must_use";
/// How the type ends, with its path or without.
const RESULT: [&str; 2] = ["`Result`", "::Result`"];
/// How Clippy names a value whose type must be used, a `Result` above all.
const TYPED: &str = "`#[must_use]` type";

pub fn found(report: &str) -> Result<Vec<Discarded>, ReadError> {
    let read = messages(report);
    read.map(|read| read.iter().filter_map(discarded).collect())
}

/// What the compiler calls an error.
pub fn errors(report: &str) -> Result<Vec<String>, ReadError> {
    let read = messages(report);
    read.map(|read| read.iter().filter_map(error).collect())
}

fn messages(report: &str) -> Result<Vec<Value>, ReadError> {
    report.lines().map(read).collect()
}

fn error(said: &Value) -> Option<String> {
    let message = &said["message"];
    let failed = message["level"] == "error";
    let text = message["message"].as_str().filter(|_| failed)?;
    Some(text.to_string())
}

fn read(line: &str) -> Result<Value, ReadError> {
    serde_json::from_str(line).map_err(|error| unreadable(error.to_string()))
}

fn discarded(said: &Value) -> Option<Discarded> {
    let message = &said["message"];
    if !is_discard(message) {
        return None;
    }
    let mut spans = message["spans"].as_array()?.iter();
    let span = spans.find(|span| span["is_primary"] == true)?;
    let line = span["line_start"].as_u64()? as usize;
    let text = span["text"][0]["text"].as_str()?.trim().to_string();
    let path = span["file_name"].as_str()?.to_string();
    let mark = Mark { line, text };
    Some(Discarded { path, mark })
}

fn is_discard(message: &Value) -> bool {
    let lint = message["code"]["code"].as_str().unwrap_or_default();
    let said = message["message"].as_str().unwrap_or_default();
    let unbound = lint == UNBOUND && said.contains(TYPED);
    let unused = lint == UNUSED && RESULT.iter().any(|named| said.contains(named));
    lint == DISALLOWED || unbound || unused
}
