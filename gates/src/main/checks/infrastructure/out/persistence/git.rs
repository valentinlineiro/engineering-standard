use super::super::process::fed;
use crate::checks::domain::shared::{ReadError, unreadable};
use crate::checks::infrastructure::out::process::Feeding;
use std::path::Path;
use std::process::Command;

pub(in crate::checks::infrastructure::out) struct Git<'held>(pub &'held Path);

impl Git<'_> {
    pub fn output(&self, arguments: &[&str]) -> Result<String, ReadError> {
        let mut git = Command::new("git");
        git.arg("-C").arg(self.0).args(arguments);
        git.env("GIT_NO_REPLACE_OBJECTS", "1");
        let output = git.output()?;
        if !output.status.success() {
            return Err(unreadable(String::from_utf8_lossy(&output.stderr)));
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    /// The content of every object, read by one process.
    pub fn blobs(&self, objects: &[&str]) -> Result<Vec<Vec<u8>>, ReadError> {
        let mut git = Command::new("git");
        git.arg("-C").arg(self.0).args(["cat-file", "--batch"]);
        git.env("GIT_NO_REPLACE_OBJECTS", "1");
        let output = fed(Feeding {
            command: git,
            text: objects.join("\n"),
        })?;
        let mut rest = output.as_slice();
        let mut contents = Vec::with_capacity(objects.len());
        for _ in objects {
            let (content, left) = next_blob(rest)?;
            contents.push(content.to_vec());
            rest = left;
        }
        Ok(contents)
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

fn length(written: &str) -> Result<usize, ReadError> {
    written
        .parse()
        .map_err(|_| unreadable("an object cannot be read"))
}

/// Takes one `<id> blob <size>` header and its content off the output.
fn next_blob(rest: &[u8]) -> Result<(&[u8], &[u8]), ReadError> {
    let cut = || unreadable("an object cannot be read");
    let end = rest
        .iter()
        .position(|byte| *byte == b'\n')
        .ok_or_else(cut)?;
    let header = String::from_utf8_lossy(&rest[..end]);
    let size = header.rsplit_once(" blob ").ok_or_else(cut)?;
    let size = length(size.1)?;
    let after = rest.get(end + 1..).ok_or_else(cut)?;
    let content = after.get(..size).ok_or_else(cut)?;
    let left = after.get(size + 1..).ok_or_else(cut)?;
    Ok((content, left))
}

pub(super) fn normalized(text: &str) -> String {
    text.trim_start_matches('\u{feff}').replace("\r\n", "\n")
}
