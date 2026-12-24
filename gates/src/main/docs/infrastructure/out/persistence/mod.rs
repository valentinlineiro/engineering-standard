pub mod markdown;

use crate::docs::application::repository::Repository;
use crate::docs::domain::snapshot::{Document, Parts, ReadError, Snapshot, is_fixture};
use markdown::{Source, parse};
use std::path::PathBuf;
use std::process::Command;

const JOURNEYS: &str = "journeys";

pub struct GitRepository {
    root: PathBuf,
}

impl GitRepository {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn tracked(&self) -> Result<Vec<String>, ReadError> {
        let mut git = Command::new("git");
        git.arg("-C").arg(&self.root).args(["ls-files", "-z"]);
        let output = git.output().map_err(unreadable)?;
        if !output.status.success() {
            return Err(unreadable(String::from_utf8_lossy(&output.stderr)));
        }
        let listed = String::from_utf8(output.stdout).map_err(unreadable)?;
        let paths = listed.split_terminator('\0');
        let present = paths.filter(|path| self.root.join(path).exists());
        Ok(present.map(str::to_string).collect())
    }

    fn read(&self, path: &str) -> Result<String, ReadError> {
        let file = self.root.join(path);
        let linked = file.is_symlink();
        if linked {
            return Err(unreadable(format!("{path}: symbolic link")));
        }
        let text = std::fs::read_to_string(file);
        let text = text.map_err(|error| unreadable(format!("{path}: {error}")))?;
        Ok(normalized(&text))
    }

    fn document(&self, path: &str) -> Result<Document, ReadError> {
        let text = self.read(path)?;
        let path = path.to_string();
        Ok(parse(Source { path, text }))
    }

    fn journeys(&self, paths: &[String]) -> Result<Vec<String>, ReadError> {
        if !paths.iter().any(|path| path == JOURNEYS) {
            return Ok(Vec::new());
        }
        let text = self.read(JOURNEYS)?;
        let lines = text.lines().filter(|line| !line.trim().is_empty());
        Ok(lines.map(str::to_string).collect())
    }
}

impl Repository for GitRepository {
    fn snapshot(&self) -> Result<Snapshot, ReadError> {
        let paths = self.tracked()?;
        let documents = paths.iter().filter(|path| is_document(path));
        let parts = Parts {
            documents: documents
                .map(|path| self.document(path))
                .collect::<Result<_, _>>()?,
            journeys: self.journeys(&paths)?,
            paths,
        };
        Ok(Snapshot::new(parts))
    }
}

fn is_document(path: &str) -> bool {
    path.ends_with(".md") && !is_fixture(path)
}

fn normalized(text: &str) -> String {
    text.trim_start_matches('\u{feff}').replace("\r\n", "\n")
}

pub fn top_level() -> PathBuf {
    let mut git = Command::new("git");
    git.args(["rev-parse", "--show-toplevel"]);
    let output = git.output().ok().filter(|found| found.status.success());
    let text = output.and_then(|found| String::from_utf8(found.stdout).ok());
    text.map_or_else(|| ".".into(), |root| root.trim_end().into())
}

fn unreadable(cause: impl ToString) -> ReadError {
    ReadError {
        message: cause.to_string(),
    }
}
