pub mod agents;
mod contents;
mod declaration;
mod declarations;
pub(super) mod git;
mod history;
pub mod markdown;
mod sizes;
mod standard;
pub mod tables;

pub use declaration::declaration;
pub use history::GitHistory;
pub use standard::GitStandard;

use crate::checks::application::repository::Repository;
use crate::checks::domain::contents::Tracked;
use crate::checks::domain::snapshot::{Parts, ReadError, Snapshot, is_fixture};
use git::Git;
use markdown::parse;
use std::path::{Path, PathBuf};

const JOURNEYS: &str = "journeys";

pub struct GitRepository {
    root: PathBuf,
}

impl GitRepository {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

impl Repository for GitRepository {
    fn snapshot(&self) -> Result<Snapshot, ReadError> {
        let (paths, texts) = contents::texts(&self.root)?;
        let (journeys, documents): (Vec<_>, Vec<_>) = texts
            .into_iter()
            .partition(|source| source.path == JOURNEYS);
        let lines = journeys.iter().flat_map(|source| source.text.lines());
        let lines = lines.filter(|line| !line.trim().is_empty());
        Ok(Snapshot::new(Parts {
            documents: documents.into_iter().map(parse).collect(),
            journeys: lines.map(str::to_string).collect(),
            paths,
        }))
    }

    fn tracked(&self) -> Result<Vec<Tracked>, ReadError> {
        contents::tracked(&self.root)
    }

    fn exceptions(&self) -> Result<Vec<String>, ReadError> {
        contents::exceptions(&self.root)
    }
}

/// The documents and the journeys are the files whose text the snapshot holds.
fn is_read(path: &str) -> bool {
    is_document(path) || path == JOURNEYS
}

fn is_document(path: &str) -> bool {
    path.ends_with(".md") && !is_fixture(path)
}

/// What `build` makes of the top level of the repository.
pub fn rooted<Built>(build: fn(PathBuf) -> Built) -> Result<Built, ReadError> {
    Ok(build(top_level()?))
}

/// A bare repository has no work tree: git is asked from where the gate runs.
fn top_level() -> Result<PathBuf, ReadError> {
    let here = Git(Path::new("."));
    let bare = here.output(&["rev-parse", "--is-bare-repository"])?;
    if bare.trim_end() == "true" {
        return Ok(".".into());
    }
    let top = here.output(&["rev-parse", "--show-toplevel"])?;
    Ok(top.trim_end().into())
}
