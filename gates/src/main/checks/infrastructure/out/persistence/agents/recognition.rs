//! What shows an agent environment in a tree, as the adapters state it.

use super::yaml::{documents, mappings};
use crate::checks::domain::shared::is_fixture;
use yaml_rust2::Yaml;

const CLAUDE_CODE: &str =
    include_str!("../../../../../../../../adapters/claude-code/environment-paths");
/// Harnesses no adapter reads: their environments are found all the same.
const OTHERS: &str =
    include_str!("../../../../../../../../adapters/other-harnesses/environment-paths");
const ACTIONS: &str = include_str!("../../../../../../../../adapters/claude-code/actions");

/// Whether a harness loads the file, or the folder it stands for. A file system
/// that ignores case loads it in any case.
pub fn marks(path: &str) -> bool {
    let path = format!("/{}", path.to_lowercase());
    let mut entries = CLAUDE_CODE.lines().chain(OTHERS.lines());
    entries.any(|entry| {
        let entry = format!("/{entry}");
        let is_folder = entry.ends_with('/') && path.contains(&entry);
        is_folder || path.ends_with(entry.trim_end_matches('/'))
    })
}

/// Whether the file is one a forge runs steps from.
pub fn is_workflow(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    let is_yaml = path.ends_with(".yml") || path.ends_with(".yaml");
    (path.starts_with(".github/") && is_yaml) || matches!(name, "action.yml" | "action.yaml")
}

/// Whether a step of the workflow runs a harness. A file that cannot be read is
/// taken to when it names an action that runs one.
pub fn uses(workflow: &str) -> bool {
    let read = documents(workflow);
    if read.is_err() {
        return names_an_action(workflow);
    }
    let mut documents = read.iter();
    documents.any(|documents| mappings(documents).into_iter().any(is_harness_step))
}

fn names_an_action(text: &str) -> bool {
    let text = text.to_lowercase().replace('\\', "/");
    ACTIONS.lines().any(|action| text.contains(action))
}

/// A step, or a job that calls a workflow, whose action runs a harness. What
/// runs from a fixture cannot be judged, fixtures being left out.
pub(super) fn is_harness_step(node: &Yaml) -> bool {
    let written = node["uses"].as_str().unwrap_or_default().trim();
    let used = normalized(written);
    let is_hidden = written.starts_with('.') && is_fixture(&used);
    is_hidden
        || ACTIONS.lines().any(|action| {
            let rest = used.strip_prefix(action);
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(['@', '/']))
        })
}

/// The path as a runner takes it: either slash, no empty part, `..` applied.
fn normalized(used: &str) -> String {
    let used = used.to_lowercase().replace('\\', "/");
    let mut kept = Vec::new();
    for part in used.split('/') {
        match part {
            "" | "." => {}
            ".." => drop(kept.pop()),
            _ => kept.push(part),
        }
    }
    kept.join("/")
}
