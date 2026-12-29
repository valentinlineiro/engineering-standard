pub mod config;
mod folder;
pub mod report;
mod staged;
mod tool;

use std::ffi::OsString;
use std::path::PathBuf;

use crate::checks::application::scanner::Scanner;
use crate::checks::domain::secrets::Leak;
use crate::checks::domain::shared::{ReadError, unreadable};
use crate::checks::infrastructure::out::persistence::git::Git;
use folder::Folder;
use tool::Tool;

const HISTORY: [&str; 2] = [
    "--revision=HEAD",
    "--include=merges,commit-messages,tag-messages",
];

/// The pinned `betterleaks`, run on a repository.
pub struct Betterleaks {
    root: PathBuf,
}

impl Betterleaks {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn history(&self, tool: &Tool) -> Result<Vec<Leak>, ReadError> {
        let git = Git(&self.root);
        let head = git.output(&["rev-list", "-n1", "--ignore-missing", "HEAD"])?;
        if head.is_empty() {
            return Ok(Vec::new());
        }
        let mut source = vec![OsString::from("git"), self.root.clone().into()];
        source.extend(HISTORY.map(OsString::from));
        tool.scan(&source)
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
        let tool = Tool::pinned(&folder.path)?;
        let mut leaks = self.history(&tool)?;
        let tree = staged::copied(staged::Copy {
            root: &self.root,
            folder: &folder.path,
        })?;
        leaks.extend(tool.within(tree).scan(&["fs".into(), ".".into()])?);
        Ok(leaks)
    }
}
