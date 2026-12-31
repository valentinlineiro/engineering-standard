pub mod config;
mod copies;
mod folder;
pub mod listing;
pub mod places;
pub mod report;
pub mod text;
mod tool;

use std::ffi::OsString;
use std::path::PathBuf;

use crate::checks::application::scanner::Scanner;
use crate::checks::domain::secrets::Leak;
use crate::checks::domain::shared::{ReadError, unreadable};
use crate::checks::infrastructure::out::persistence::git::Git;
use folder::Folder;
use listing::{Entry, distinct, entries};
use tool::Tool;

const HISTORY: [&str; 2] = [
    "--revision=HEAD",
    "--include=merges,commit-messages,tag-messages",
];
const COMMITTED: [&str; 11] = [
    "log",
    "--reverse",
    "--root",
    "--diff-merges=separate",
    "--raw",
    "-z",
    "--no-abbrev",
    "--no-renames",
    "--diff-filter=ACMT",
    "--format=%H",
    "HEAD",
];
const STAGED: [&str; 7] = [
    "diff",
    "--cached",
    "--raw",
    "-z",
    "--no-abbrev",
    "--no-renames",
    "--diff-filter=ACMT",
];

/// The pinned `betterleaks`, run on a repository.
pub struct Betterleaks {
    root: PathBuf,
}

impl Betterleaks {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Whether `HEAD` has a commit.
    fn born(&self) -> Result<bool, ReadError> {
        let asked = ["rev-list", "-n1", "--ignore-missing", "HEAD"];
        Ok(!Git(&self.root).output(&asked)?.is_empty())
    }

    fn patched(&self, tool: &Tool) -> Result<Vec<Leak>, ReadError> {
        if !self.born()? {
            return Ok(Vec::new());
        }
        let mut source = vec![OsString::from("git"), self.root.clone().into()];
        source.extend(HISTORY.map(OsString::from));
        tool.scan(&source)
    }

    /// The versions of the history, oldest first, and the staged ones.
    fn versions(&self) -> Result<Vec<Entry>, ReadError> {
        let git = Git(&self.root);
        let mut versions = Vec::new();
        if self.born()? {
            versions = entries(&git.output(&COMMITTED)?)?;
        }
        versions.extend(entries(&git.output(&STAGED)?)?);
        Ok(distinct(versions))
    }

    fn whole(&self) -> Result<(), ReadError> {
        let asked = ["rev-parse", "--is-shallow-repository"];
        let shallow = Git(&self.root).output(&asked)?;
        if shallow.trim_end() == "false" {
            return Ok(());
        }
        Err(unreadable("the clone is shallow, its history is not whole"))
    }
}

impl Scanner for Betterleaks {
    fn leaks(&self) -> Result<Vec<Leak>, ReadError> {
        self.whole()?;
        let folder = Folder::new()?;
        let found = self.scanned(&folder);
        folder.removed()?;
        found
    }
}

impl Betterleaks {
    fn scanned(&self, folder: &Folder) -> Result<Vec<Leak>, ReadError> {
        let tool = Tool::pinned(&folder.path)?;
        let patched = self.patched(&tool)?;
        let versions = self.versions()?;
        let tree = copies::copied(copies::Copies {
            root: &self.root,
            folder: &folder.path,
            entries: &versions,
        })?;
        let copied = tool.within(tree).scan(&["fs".into(), ".".into()])?;
        places::placed(places::Found {
            copied,
            patched,
            entries: &versions,
        })
    }
}
