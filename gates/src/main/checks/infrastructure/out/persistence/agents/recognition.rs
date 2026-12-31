//! What shows an agent environment in a tree, as the adapters state it.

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

/// Whether what a step uses is an action that runs a harness, or cannot be
/// read from its line: fail closed on escapes and values written below.
pub fn uses(workflow: &str) -> bool {
    let lines = workflow.lines().map(str::trim_start);
    let mut written = lines.filter(|line| !line.starts_with('#'));
    written.any(|line| {
        let line = line.replace(['"', '\''], "").to_lowercase();
        let mut after = line.split("uses").skip(1);
        after.any(|rest| {
            let value = rest.trim_start().strip_prefix(':');
            value.is_some_and(runs_a_harness)
        })
    })
}

fn runs_a_harness(value: &str) -> bool {
    let ends = |letter: char| letter.is_whitespace() || letter == ',' || letter == '}';
    let value = value.trim_start().split(ends).next().unwrap_or_default();
    let unread = value.is_empty() || value.starts_with(['>', '|']) || value.contains('\\');
    unread
        || ACTIONS.lines().any(|action| {
            let rest = value.strip_prefix(action);
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(['@', '/']))
        })
}
