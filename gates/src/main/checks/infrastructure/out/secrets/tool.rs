use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use super::{config, report};
use crate::checks::domain::secrets::Leak;
use crate::checks::domain::shared::{ReadError, unreadable};

const PROGRAM: &str = "betterleaks";
const PINNED: &str = include_str!("../../../../../../../adapters/secrets/version");
/// What the tool and the `git` it runs need. Nothing else reaches them.
const PASSED: [&str; 2] = ["PATH", "HOME"];
const FLAGS: [&str; 6] = [
    "--no-allow-signatures",
    "--redact",
    "--silent",
    "--no-color",
    "--exit-code=0",
    "--output=-",
];

/// The pinned tool with its configuration written, run from a directory.
pub(super) struct Tool {
    configuration: PathBuf,
    directory: PathBuf,
}

impl Tool {
    pub(super) fn pinned(folder: &Path) -> Result<Tool, ReadError> {
        same_version(folder)?;
        let shown = output(Call {
            directory: folder,
            arguments: ["config", "show", "toml"].map(OsString::from).to_vec(),
        })?;
        let shown = String::from_utf8(shown.stdout)?;
        let configuration = folder.join("open.toml");
        fs::write(&configuration, config::open(&shown)?)?;
        Ok(Tool {
            configuration,
            directory: folder.to_path_buf(),
        })
    }

    pub(super) fn within(self, directory: PathBuf) -> Tool {
        Tool { directory, ..self }
    }

    pub(super) fn scan(&self, source: &[OsString]) -> Result<Vec<Leak>, ReadError> {
        let mut arguments = source.to_vec();
        arguments.extend(["--config".into(), self.configuration.clone().into()]);
        arguments.extend(FLAGS.map(OsString::from));
        let found = output(Call {
            directory: &self.directory,
            arguments,
        })?;
        if report::left_out(&String::from_utf8_lossy(&found.stderr)) {
            return Err(unreadable(format!("{PROGRAM} skipped part of the content")));
        }
        report::leaks(&String::from_utf8_lossy(&found.stdout))
    }
}

/// Fails unless the installed tool is the pinned one.
fn same_version(folder: &Path) -> Result<(), ReadError> {
    let found = output(Call {
        directory: folder,
        arguments: vec!["version".into()],
    })?;
    let found = String::from_utf8_lossy(&found.stdout);
    if found.trim() == PINNED.trim() {
        return Ok(());
    }
    let message = format!("{PROGRAM} {} is not the pinned one", found.trim());
    Err(unreadable(message))
}

struct Call<'held> {
    directory: &'held Path,
    arguments: Vec<OsString>,
}

/// Runs the tool with an environment of its own and fails when it does.
fn output(call: Call<'_>) -> Result<Output, ReadError> {
    let Call {
        directory,
        arguments,
    } = call;
    let mut command = Command::new(PROGRAM);
    command.args(arguments).current_dir(directory).env_clear();
    command.env("GIT_NO_REPLACE_OBJECTS", "1");
    let passed = PASSED.iter();
    command.envs(passed.filter_map(|name| Some((name, std::env::var_os(name)?))));
    let found = started(command.output())?;
    if found.status.success() {
        return Ok(found);
    }
    let log = String::from_utf8_lossy(&found.stderr);
    Err(unreadable(format!("{PROGRAM} failed: {}", log.trim())))
}

fn started(found: std::io::Result<Output>) -> Result<Output, ReadError> {
    found.map_err(|error| unreadable(format!("{PROGRAM} cannot be run: {error}")))
}
