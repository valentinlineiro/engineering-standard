use crate::checks::domain::shared::{ReadError, unreadable};
use std::io::Write;
use std::process::{Command, Stdio};
use std::thread::JoinHandle;

pub(super) struct Feeding {
    pub(super) command: Command,
    pub(super) text: String,
}

/// Runs the command with the text on its input, written while the output is read.
pub(super) fn fed(asked: Feeding) -> Result<Vec<u8>, ReadError> {
    let Feeding { mut command, text } = asked;
    command.stdin(Stdio::piped());
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let mut input = child.stdin.take().ok_or_else(|| unreadable("no input"))?;
    let writer = std::thread::spawn(move || input.write_all(text.as_bytes()));
    let output = child.wait_with_output()?;
    let written = joined(writer)?;
    if !output.status.success() {
        return Err(unreadable(String::from_utf8_lossy(&output.stderr)));
    }
    written?;
    Ok(output.stdout)
}

/// What the writing thread ended with.
fn joined(writer: JoinHandle<std::io::Result<()>>) -> Result<std::io::Result<()>, ReadError> {
    writer.join().map_err(|_| unreadable("input not written"))
}
