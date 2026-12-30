use super::declaration::{Unread, declaration, unread};
use super::git::Git;
use super::markdown::Source;
use super::sizes::{Since, sizes};
use crate::checks::application::changes::Changes;
use crate::checks::domain::change::{Change, Declaration, Parts, Record, Records};
use crate::checks::domain::shared::{ReadError, is_declaration, is_record};
use std::path::PathBuf;

const CONTROL: &str = "control-paths";
/// How git starts the mode of a file that is not a link or a submodule.
const REGULAR: &str = "100";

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

    /// The change records the head holds and the base does not.
    fn declarations(&self, commit: &str) -> Result<Vec<Declaration>, ReadError> {
        let base = self.git().files(commit)?;
        let head = self.git().files("HEAD")?;
        let records = head.into_iter().filter(|path| is_declaration(path));
        let added = records.filter(|path| !base.contains(path));
        added.map(|path| self.declared(path)).collect()
    }

    /// One record. A file that cannot be one is its own fault, so that the
    /// other checks of the change still run.
    fn declared(&self, path: String) -> Result<Declaration, ReadError> {
        let entry = self.git().output(&["ls-tree", "HEAD", "--", &path])?;
        if !entry.starts_with(REGULAR) {
            let fault = "not a regular file";
            return Ok(unread(Unread { path, fault }));
        }
        Ok(self.written(path))
    }

    fn written(&self, path: String) -> Declaration {
        match self.git().text(format!("HEAD:{path}")) {
            Ok(text) => declaration(Source { path, text }),
            Err(_) => unread(Unread {
                path,
                fault: "cannot be read",
            }),
        }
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
                declarations: self.declarations(commit)?,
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
