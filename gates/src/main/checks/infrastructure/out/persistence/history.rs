use super::declarations::added;
use super::git::Git;
use super::sizes::{Since, sizes};
use crate::checks::application::changes::Changes;
use crate::checks::domain::change::{Change, Parts, Record, Records};
use crate::checks::domain::shared::{ReadError, is_record};
use std::path::PathBuf;

const CONTROL: &str = "control-paths";

/// A path as a commit holds it.
struct Kept<'held> {
    commit: &'held str,
    path: &'held str,
}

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

    fn record(&self, named: Kept<'_>) -> Result<Record, ReadError> {
        let Kept { commit, path } = named;
        let kept = self.git().files("HEAD")?.iter().any(|file| file == path);
        let after = kept.then(|| self.git().text(format!("HEAD:{path}")));
        Ok(Record {
            path: path.to_string(),
            before: self.git().text(format!("{commit}:{path}"))?,
            after: after.transpose()?,
        })
    }

    fn records(&self, commit: &str) -> Result<Vec<Record>, ReadError> {
        let files = self.git().files(commit)?;
        let records = files.iter().filter(|path| is_record(path));
        records
            .map(|path| self.record(Kept { commit, path }))
            .collect()
    }

    fn control(&self, commit: &str) -> Result<Vec<String>, ReadError> {
        if !self.git().files(commit)?.iter().any(|file| file == CONTROL) {
            return Ok(Vec::new());
        }
        let text = self.git().text(format!("{commit}:{CONTROL}"))?;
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
        let commit = self.git().merge_base(base)?;
        let commit = commit.as_str();
        let parts = Parts {
            paths: self.paths(commit)?,
            records: Records {
                decisions: self.records(commit)?,
                declarations: added(Since {
                    git: self.git(),
                    commit,
                })?,
            },
            control: self.control(commit)?,
            sizes: sizes(Since {
                git: self.git(),
                commit,
            })?,
        };
        Ok(Change::new(parts))
    }
}
