use super::agents::environments;
use super::declarations::touched;
use super::git::Git;
use super::sizes::{Since, sizes};
use crate::checks::application::changes::Changes;
use crate::checks::domain::agents::Environments;
use crate::checks::domain::change::{Change, Parts, Record, Records};
use crate::checks::domain::shared::{ReadError, is_record};
use std::path::PathBuf;

const CONTROL: &str = "control-paths";
const EXCEPTIONS: &str = "exceptions";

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

    /// The lines a commit holds in a file, none when it does not hold it.
    fn lines(&self, named: Kept<'_>) -> Result<Vec<String>, ReadError> {
        let Kept { commit, path } = named;
        if !self.git().files(commit)?.iter().any(|file| file == path) {
            return Ok(Vec::new());
        }
        let text = self.git().text(format!("{commit}:{path}"))?;
        Ok(text.lines().map(str::to_string).collect())
    }

    fn parts(&self, commit: &str) -> Result<Parts, ReadError> {
        Ok(Parts {
            paths: self.paths(commit)?,
            records: Records {
                decisions: self.records(commit)?,
                ..touched(Since {
                    git: self.git(),
                    commit,
                })?
            },
            control: self.lines(Kept {
                commit,
                path: CONTROL,
            })?,
            sizes: sizes(Since {
                git: self.git(),
                commit,
            })?,
        })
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
        let parts = self.parts(commit.as_str())?;
        Ok(Change::new(parts))
    }

    fn environments(&self, base: &str) -> Result<Environments, ReadError> {
        let commit = self.git().merge_base(base)?;
        environments(Since {
            git: self.git(),
            commit: commit.as_str(),
        })
    }

    fn standing(&self, base: &str) -> Result<Vec<String>, ReadError> {
        let commit = self.git().merge_base(base)?;
        let commit = commit.as_str();
        self.lines(Kept {
            commit,
            path: EXCEPTIONS,
        })
    }
}
