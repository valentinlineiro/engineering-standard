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
}

pub(super) fn unreadable(cause: impl ToString) -> ReadError {
    ReadError {
        message: cause.to_string(),
    }
}

pub(super) fn normalized(text: &str) -> String {
    text.trim_start_matches('\u{feff}').replace("\r\n", "\n")
}
