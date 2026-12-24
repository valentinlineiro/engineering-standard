use crate::checks::domain::shared::ReadError;
use std::path::Path;
use std::process::Command;

pub(super) struct Git<'a>(pub &'a Path);

impl Git<'_> {
    pub fn output(&self, arguments: &[&str]) -> Result<String, ReadError> {
        let mut git = Command::new("git");
        git.arg("-C").arg(self.0).args(arguments);
        let output = git.output().map_err(unreadable)?;
        if !output.status.success() {
            return Err(unreadable(String::from_utf8_lossy(&output.stderr)));
        }
        String::from_utf8(output.stdout).map_err(unreadable)
    }

    pub fn files(&self, commit: &str) -> Result<Vec<String>, ReadError> {
        let listed = self.output(&["ls-tree", "-r", "-z", "--name-only", commit])?;
        Ok(listed.split_terminator('\0').map(str::to_string).collect())
    }

    pub fn text(&self, object: String) -> Result<String, ReadError> {
        let content = self.output(&["cat-file", "blob", &object])?;
        Ok(normalized(&content))
    }

    pub fn merge_base(&self, base: &str) -> Result<String, ReadError> {
        if base.starts_with('-') {
            return Err(unreadable("the base is not a revision"));
        }
        let found = self.output(&["merge-base", base, "HEAD"])?;
        Ok(found.trim_end().to_string())
    }
}

pub(super) fn unreadable(cause: impl ToString) -> ReadError {
    ReadError {
        message: cause.to_string(),
    }
}

pub(super) fn normalized(text: &str) -> String {
    text.trim_start_matches('\u{feff}').replace("\r\n", "\n")
}
