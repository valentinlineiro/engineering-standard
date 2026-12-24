use super::git::{Git, normalized, unreadable};
use crate::checks::application::changes::Changes;
use crate::checks::domain::change::{Change, Parts, Record};
use crate::checks::domain::shared::{ReadError, is_record};
use std::path::PathBuf;

const CONTROL: &str = "control-paths";

pub struct GitHistory {
    root: PathBuf,
}

impl GitHistory {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn git(&self) -> Git<'_> {
        Git(&self.root)
    }

    fn files(&self, commit: &str) -> Result<Vec<String>, ReadError> {
        let listed = self
            .git()
            .output(&["ls-tree", "-r", "-z", "--name-only", commit])?;
        Ok(listed.split_terminator('\0').map(str::to_string).collect())
    }

    fn text(&self, object: String) -> Result<String, ReadError> {
        let content = self.git().output(&["cat-file", "blob", &object])?;
        Ok(normalized(&content))
    }

    fn record(&self, named: (&str, &str)) -> Result<Record, ReadError> {
        let (commit, path) = named;
        let kept = self.files("HEAD")?.iter().any(|file| file == path);
        let after = kept.then(|| self.text(format!("HEAD:{path}")));
        Ok(Record {
            path: path.to_string(),
            before: self.text(format!("{commit}:{path}"))?,
            after: after.transpose()?,
        })
    }

    fn records(&self, commit: &str) -> Result<Vec<Record>, ReadError> {
        let files = self.files(commit)?;
        let records = files.iter().filter(|path| is_record(path));
        records.map(|path| self.record((commit, path))).collect()
    }

    fn control(&self, commit: &str) -> Result<Vec<String>, ReadError> {
        if !self.files(commit)?.iter().any(|file| file == CONTROL) {
            return Ok(Vec::new());
        }
        let text = self.text(format!("{commit}:{CONTROL}"))?;
        Ok(text.lines().map(str::to_string).collect())
    }

    fn paths(&self, commit: &str) -> Result<Vec<String>, ReadError> {
        let diff = [
            "diff",
            "--no-renames",
            "--ignore-submodules=none",
            "--name-only",
            "-z",
            commit,
            "HEAD",
        ];
        let listed = self.git().output(&diff)?;
        Ok(listed.split_terminator('\0').map(str::to_string).collect())
    }
}

impl Changes for GitHistory {
    fn since(&self, base: &str) -> Result<Change, ReadError> {
        if base.starts_with('-') {
            return Err(unreadable("the base is not a revision"));
        }
        let found = self.git().output(&["merge-base", base, "HEAD"])?;
        let commit = found.trim_end();
        let parts = Parts {
            paths: self.paths(commit)?,
            records: self.records(commit)?,
            control: self.control(commit)?,
        };
        Ok(Change::new(parts))
    }
}
