//! The command of one test run, as the gate asks nextest for it.

use super::nextest::Run;
use super::targets::Targets;
use crate::checks::domain::shared::{ReadError, unreadable};
use crate::checks::infrastructure::out::config::prefixed;
use crate::checks::infrastructure::out::metadata::Metadata;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ARGUMENTS: [&str; 9] = [
    "nextest",
    "run",
    "--profile",
    "gate",
    "--retries",
    "0",
    "--no-tests=pass",
    "--user-config-file",
    "none",
];
/// What a variable of nextest is named, any of which could change a run.
const INHERITED: &str = "NEXTEST_";

pub(super) struct Asked<'held> {
    pub run: &'held Run<'held>,
    pub targets: &'held Targets,
}

/// What the run of the named targets printed, and how it ended.
pub(super) fn spawned(asked: Asked<'_>) -> Result<Output, ReadError> {
    let Asked { run, targets } = asked;
    let folder = run.scratch.folder();
    let own = Metadata::of(&run.root.join(run.product))?.folder("target_directory")?;
    let mut cargo = nextest(Built {
        folder,
        into: own.join(run.building.apart),
        targets,
    })?;
    cargo.current_dir(folder.join("tree").join(run.product));
    started(cargo.output())
}

fn started(output: io::Result<Output>) -> Result<Output, ReadError> {
    output.map_err(|error| unreadable(format!("cargo-nextest did not start: {error}")))
}

struct Built<'held> {
    folder: &'held Path,
    into: PathBuf,
    targets: &'held Targets,
}

/// nextest as the gate asks it, building apart in the product's own target. It
/// is started by its own name, so that no alias of Cargo stands for it.
fn nextest(asked: Built<'_>) -> Result<Command, ReadError> {
    let Built {
        folder,
        into,
        targets,
    } = asked;
    let config = folder.join("nextest.toml");
    fs::write(&config, configured(&folder.join("store")))?;
    let mut cargo = Command::new("cargo-nextest");
    cargo.args(ARGUMENTS).arg("--config-file").arg(&config);
    cargo.arg("--target-dir").arg(into);
    cargo.arg("--package").arg(&targets.package);
    cargo.args(targets.roots.keys().flat_map(|name| ["--test", name]));
    for name in prefixed(INHERITED) {
        cargo.env_remove(name);
    }
    Ok(cargo)
}

/// No retries, so that a test that fails once has failed, and an end to a test
/// that hangs.
fn configured(store: &Path) -> String {
    let store = store.display().to_string();
    format!(
        "[store]\ndir = {store:?}\n[profile.gate]\nretries = 0\nfail-fast = false\n\
         slow-timeout = {{ period = \"60s\", terminate-after = 2 }}\n\
         [profile.gate.junit]\npath = \"junit.xml\"\n"
    )
}
