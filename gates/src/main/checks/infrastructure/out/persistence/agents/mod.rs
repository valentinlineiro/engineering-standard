//! The agent environments of a repository: what `agents` states and what the
//! tree of the change shows.

pub mod frontmatter;
pub mod listing;
pub mod models;
pub mod recognition;
pub mod servers;
pub mod settings;
pub mod source;
pub mod workflows;
mod yaml;

use super::git::Git;
use super::sizes::Since;
use crate::checks::domain::agents::{Environments, Form, Named};
use crate::checks::domain::shared::{ReadError, is_fixture};
use listing::{LIST, defined};
use recognition::{is_workflow, marks, uses};
use source::Source;

const SKILL_FOLDERS: [&str; 3] = [".claude/agents/", ".claude/commands/", ".claude/skills/"];
const SETTINGS: [&str; 2] = [".claude/settings.json", ".claude/settings.local.json"];
const SERVERS: &str = ".mcp.json";
/// The modes of a plain file start so; a link or a submodule does not.
const FILE_MODE: &str = "100";

type Reader = fn(Source<'_>) -> Vec<Named>;

/// What `agents` and the files of the change name for environments to run.
pub(super) fn components(git: &Git<'_>) -> Result<Vec<Named>, ReadError> {
    let other = not_plain(git)?;
    let tree = git.files("HEAD")?.into_iter();
    let tree: Vec<String> = tree.filter(|path| !other.contains(path)).collect();
    let text = git.text(format!("HEAD:{LIST}"))?;
    let listed = Source {
        path: LIST,
        text: &text,
        tree: &tree,
    };
    let mut named = listing::named(listed)?;
    named.extend(other.iter().filter_map(|path| elsewhere(path)));
    for path in tree.iter().filter(|path| !is_fixture(path)) {
        let tree = &tree;
        named.extend(committed(Committed { git, path, tree })?);
    }
    Ok(named)
}

/// The links and submodules of the tree: what they hold is not there.
fn not_plain(git: &Git<'_>) -> Result<Vec<String>, ReadError> {
    let listed = git.output(&["ls-tree", "-r", "-z", "HEAD"])?;
    let entries = listed.split_terminator('\0');
    let entries = entries.filter_map(|entry| entry.split_once('\t'));
    let other = entries.filter(|(kept, _)| !kept.starts_with(FILE_MODE));
    Ok(other.map(|(_, path)| path.to_string()).collect())
}

/// What a harness loads or a forge runs through one cannot be read here.
fn elsewhere(path: &str) -> Option<Named> {
    let is_loaded = (marks(path) || is_workflow(path)) && !is_fixture(path);
    is_loaded.then(|| Named {
        path: path.to_string(),
        identifier: "a link or a submodule".to_string(),
        form: Form::Unfixable,
    })
}

struct Committed<'held> {
    git: &'held Git<'held>,
    path: &'held str,
    tree: &'held [String],
}

/// What a file of the change names, none when no harness reads it.
fn committed(file: Committed<'_>) -> Result<Vec<Named>, ReadError> {
    let Committed { git, path, tree } = file;
    let Some(read) = reader(path) else {
        return Ok(Vec::new());
    };
    let text = &git.text(format!("HEAD:{path}"))?;
    Ok(read(Source { path, text, tree }))
}

/// Who reads what a file names, by where a harness looks for it.
fn reader(path: &str) -> Option<Reader> {
    let lower = path.to_lowercase();
    let file = lower.rsplit('/').next().unwrap_or_default();
    let is_in_a_folder = SKILL_FOLDERS.iter().any(|folder| lower.contains(folder));
    if SETTINGS.iter().any(|settings| lower.ends_with(settings)) {
        Some(settings::named)
    } else if file == SERVERS {
        Some(servers::named)
    } else if is_in_a_folder && lower.ends_with(".md") {
        Some(frontmatter::named)
    } else {
        is_workflow(path).then_some(workflows::named as Reader)
    }
}

pub(super) fn environments(since: Since<'_>) -> Result<Environments, ReadError> {
    let changed = since.unrenamed("--diff-filter=ACMT")?;
    let Since { git, commit } = since;
    let git = &git;
    Ok(Environments {
        found: found(git)?,
        changed,
        head: listed(Held {
            git,
            commit: "HEAD",
        })?,
        base: stated(Held { git, commit })?,
    })
}

struct Held<'held> {
    git: &'held Git<'held>,
    commit: &'held str,
}

/// The base states nothing when it holds no `agents` that can be read: else no
/// change could be assessed, the one that repairs it included.
fn stated(held: Held<'_>) -> Result<Result<Vec<String>, ReadError>, ReadError> {
    let files = held.git.files(held.commit)?;
    if !files.iter().any(|path| path == LIST) {
        return Ok(Ok(Vec::new()));
    }
    Ok(listed(held))
}

/// git says which commit holds no `agents`.
fn listed(held: Held<'_>) -> Result<Vec<String>, ReadError> {
    let Held { git, commit } = held;
    defined(&git.text(format!("{commit}:{LIST}"))?)
}

/// The files of the change that a harness loads or that start one.
fn found(git: &Git<'_>) -> Result<Vec<String>, ReadError> {
    let files = git.files("HEAD")?.into_iter();
    let mut found = Vec::new();
    for path in files.filter(|path| !is_fixture(path)) {
        let started = is_workflow(&path) && uses(&git.text(format!("HEAD:{path}"))?);
        if started || marks(&path) {
            found.push(path);
        }
    }
    Ok(found)
}
