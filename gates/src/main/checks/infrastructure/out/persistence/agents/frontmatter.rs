//! The model an agent, command or skill file of Claude Code asks for.

use super::models;
use super::source::{Claim, Source};
use super::yaml::{documents, mappings};
use crate::checks::domain::agents::Named;
use yaml_rust2::Yaml;

const FENCE: &str = "---";
const MODEL: &str = "model";
const SERVERS: &str = "mcpServers";
/// The value that keeps the model of the run.
const INHERITED: &str = "inherit";

pub fn named(source: Source<'_>) -> Vec<Named> {
    let mut lines = source.text.lines();
    if lines.next().map(str::trim_end) != Some(FENCE) {
        return Vec::new();
    }
    let header = lines.take_while(|line| line.trim_end() != FENCE);
    let header: Vec<&str> = header.collect();
    source.claimed(claims(&header.join("\n")))
}

/// A header that cannot be read is let through unless a line of it sets what is
/// judged here: a colon left unquoted in a description is common.
fn claims(header: &str) -> Vec<Claim> {
    match documents(header) {
        Ok(documents) if documents.len() <= 1 => {
            let nodes = mappings(&documents);
            nodes.into_iter().flat_map(set_by).collect()
        }
        Ok(_) => unread(Unread {
            header,
            fault: "more than one document",
        }),
        Err(fault) => unread(Unread {
            header,
            fault: &fault,
        }),
    }
}

struct Unread<'held> {
    header: &'held str,
    fault: &'held str,
}

fn unread(found: Unread<'_>) -> Vec<Claim> {
    let Unread { header, fault } = found;
    let what = format!("frontmatter that cannot be read: {fault}");
    let unread = sets_what_is_judged(header).then(|| Claim::loose(&what));
    unread.into_iter().collect()
}

/// What one mapping of the header sets, at any depth: hooks choose a model too.
fn set_by(node: &Yaml) -> impl Iterator<Item = Claim> {
    model(&node[MODEL])
        .into_iter()
        .chain(server(&node[SERVERS]))
}

fn model(value: &Yaml) -> Option<Claim> {
    if value.is_badvalue() || value.is_null() || value.as_str() == Some(INHERITED) {
        return None;
    }
    let written = value.as_str().map(str::to_string);
    Some(models::claim(
        &written.unwrap_or_else(|| format!("{value:?}")),
    ))
}

/// Tool servers given by name are those of `.mcp.json`; one defined here is
/// not read.
fn server(servers: &Yaml) -> Option<Claim> {
    let by_name = servers.as_vec();
    let by_name = by_name.is_some_and(|servers| servers.iter().all(|one| one.as_str().is_some()));
    let is_empty = servers.as_hash().is_some_and(|servers| servers.is_empty());
    let is_set = !servers.is_badvalue() && !servers.is_null();
    let is_defined = is_set && !by_name && !is_empty;
    is_defined.then(|| Claim::loose("tool servers defined in frontmatter"))
}

fn sets_what_is_judged(header: &str) -> bool {
    let mut lines = header.lines();
    lines.any(|line| {
        let line = line.trim_start_matches([' ', '-', '"', '\'', '{']);
        let mut judged = [MODEL, SERVERS, "<<"].into_iter();
        judged.any(|key| line.starts_with(key))
    })
}
