//! The model an agent, command or skill file of Claude Code asks for.

use super::models;
use super::source::{Claim, Source};
use super::yaml::documents;
use crate::checks::domain::agents::Named;

const FENCE: &str = "---";
const MODEL: &str = "model";
/// The value that keeps the model of the run.
const INHERITED: &str = "inherit";

pub fn named(source: Source<'_>) -> Vec<Named> {
    let mut lines = source.text.lines();
    if lines.next().map(str::trim_end) != Some(FENCE) {
        return Vec::new();
    }
    let header = lines.take_while(|line| line.trim_end() != FENCE);
    let header: Vec<&str> = header.collect();
    source.claimed(chosen(&header.join("\n")).into_iter().collect())
}

/// A header that cannot be read is let through unless a line of it sets a
/// model: a colon left unquoted in a description is common.
fn chosen(header: &str) -> Option<Claim> {
    let read = documents(header).filter(|documents| documents.len() <= 1);
    let Some(documents) = read else {
        return sets_a_model(header).then(|| Claim::loose("frontmatter that cannot be read"));
    };
    let value = &documents.first()?[MODEL];
    if value.is_badvalue() || value.is_null() || value.as_str() == Some(INHERITED) {
        return None;
    }
    let written = value.as_str().map(str::to_string);
    Some(models::claim(
        &written.unwrap_or_else(|| format!("{value:?}")),
    ))
}

fn sets_a_model(header: &str) -> bool {
    let mut lines = header.lines();
    lines.any(|line| {
        let line = line.trim_start_matches([' ', '"', '\'', '{']);
        line.starts_with(MODEL) || line.starts_with("<<")
    })
}
