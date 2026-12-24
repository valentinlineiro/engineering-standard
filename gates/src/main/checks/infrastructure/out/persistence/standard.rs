use super::git::{Git, unreadable};
use super::tables::{entries, rules, unique};
use crate::checks::application::rulebook::{Asked, Rulebook};
use crate::checks::domain::coverage::{Book, Entry, Rule};
use crate::checks::domain::shared::ReadError;
use std::path::PathBuf;

const PARTS: &str = "constitution/";
const PENDING: &str = "pending-rules";

/// The constitution and the pending list as committed.
pub struct GitStandard {
    root: PathBuf,
}

impl GitStandard {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn git(&self) -> Git<'_> {
        Git(&self.root)
    }

    fn rules(&self, commit: &str) -> Result<Vec<Rule>, ReadError> {
        let files = self.git().files(commit)?;
        let parts = files
            .iter()
            .filter(|path| path.starts_with(PARTS) && path.ends_with(".md"));
        let texts = parts.map(|path| self.git().text(format!("{commit}:{path}")));
        let found = rules(&texts.collect::<Result<Vec<_>, _>>()?.join("\n\n"))?;
        if found.is_empty() {
            return Err(unreadable("no rules under constitution/"));
        }
        unique(found)
    }

    fn pending(&self, commit: &str) -> Result<Option<Vec<Entry>>, ReadError> {
        if !self.git().files(commit)?.iter().any(|file| file == PENDING) {
            return Ok(None);
        }
        let text = self.git().text(format!("{commit}:{PENDING}"))?;
        entries(&text).map(Some)
    }

    fn compared(&self, base: &str) -> Result<Book, ReadError> {
        let commit = self.git().merge_base(base)?;
        Ok(Book {
            base_rules: self.rules(&commit)?,
            base_pending: self.pending(&commit)?,
            ..self.current()?
        })
    }

    fn current(&self) -> Result<Book, ReadError> {
        Ok(Book {
            rules: self.rules("HEAD")?,
            base_rules: Vec::new(),
            pending: self.pending("HEAD")?.unwrap_or_default(),
            base_pending: None,
        })
    }
}

impl Rulebook for GitStandard {
    fn book(&self, asked: &Asked) -> Result<Book, ReadError> {
        match &asked.base {
            Some(base) => self.compared(base),
            None => self.current(),
        }
    }
}
