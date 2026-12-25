use crate::checks::domain::shared::ReadError;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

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

    /// The content of every object, read by one process.
    pub fn blobs(&self, objects: &[&str]) -> Result<Vec<Vec<u8>>, ReadError> {
        let mut git = Command::new("git");
        git.arg("-C").arg(self.0).args(["cat-file", "--batch"]);
        let output = fed((git, objects.join("\n")))?;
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

/// Runs the command with the text on its input, written while the output is read.
fn fed(asked: (Command, String)) -> Result<Vec<u8>, ReadError> {
    let (mut command, text) = asked;
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = command.spawn().map_err(unreadable)?;
    let mut input = child.stdin.take().ok_or_else(|| unreadable("no input"))?;
    let writer = std::thread::spawn(move || input.write_all(text.as_bytes()));
    let output = child.wait_with_output().map_err(unreadable)?;
    let written = writer.join().map_err(|_| unreadable("input not written"))?;
    written.map_err(unreadable)?;
    if !output.status.success() {
        return Err(unreadable("git cat-file failed"));
    }
    Ok(output.stdout)
}

/// Takes one `<id> blob <size>` header and its content off the output.
fn next_blob(rest: &[u8]) -> Result<(&[u8], &[u8]), ReadError> {
    let cut = || unreadable("an object cannot be read");
    let end = rest
        .iter()
        .position(|byte| *byte == b'\n')
        .ok_or_else(cut)?;
    let header = String::from_utf8_lossy(&rest[..end]);
    let size = header
        .rsplit_once(" blob ")
        .and_then(|found| found.1.parse::<usize>().ok());
    let size = size.ok_or_else(cut)?;
    let content = rest.get(end + 1..end + 1 + size).ok_or_else(cut)?;
    let left = rest.get(end + 2 + size..).ok_or_else(cut)?;
    Ok((content, left))
}

pub(super) fn unreadable(cause: impl ToString) -> ReadError {
    ReadError {
        message: cause.to_string(),
    }
}

pub(super) fn normalized(text: &str) -> String {
    text.trim_start_matches('\u{feff}').replace("\r\n", "\n")
}
