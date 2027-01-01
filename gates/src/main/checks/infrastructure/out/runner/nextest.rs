//! One run of the tests of a product.

use super::junit::{self, Report};
use super::refused::{Cloned, refused};
use super::targets::{self, Targets};
use crate::checks::domain::change::Outcome;
use crate::checks::domain::shared::{ReadError, unreadable};
use crate::checks::infrastructure::out::metadata::Metadata;
use crate::checks::infrastructure::out::persistence::git::Git;
use crate::checks::infrastructure::out::scratch::Scratch;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// The gate's own folder in the product's target, shared with Clippy.
const APART: &str = "gate";
/// The exit statuses of a run that wrote its report: all passed, or some failed.
const REPORTED: [Option<i32>; 2] = [Some(0), Some(100)];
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

pub(super) struct Run<'held> {
    pub scratch: &'held Scratch,
    pub root: &'held Path,
    pub product: &'held str,
}

/// What the tests of the committed product did.
pub(super) fn outcomes(run: Run<'_>) -> Result<Vec<Outcome>, ReadError> {
    let tree = run.scratch.folder().join("tree");
    let cloned = tree.display().to_string();
    Git(run.root).output(&["clone", "--quiet", ".", &cloned])?;
    let product = run.product;
    refused(Cloned {
        tree: &tree,
        product,
    })?;
    let targets = targets::of(&tree.join(product))?;
    if targets.levels.is_empty() {
        return Ok(Vec::new());
    }
    tested(Tested { run, targets })
}

struct Tested<'held> {
    run: Run<'held>,
    targets: Targets,
}

/// The run of the named targets, and what its report tells.
fn tested(tested: Tested<'_>) -> Result<Vec<Outcome>, ReadError> {
    let Tested { run, targets } = tested;
    let folder = run.scratch.folder();
    let product = run.product;
    let mut cargo = nextest(Asked {
        folder,
        own: &run.root.join(product),
        targets: &targets,
    })?;
    cargo.current_dir(folder.join("tree").join(product));
    let output = cargo.output().map_err(unstarted)?;
    reported(Ran { output, product })?;
    let xml = &fs::read_to_string(folder.join("store/gate/junit.xml"))?;
    let levels = &targets.levels;
    junit::outcomes(Report {
        product,
        xml,
        levels,
    })
}

fn unstarted(error: std::io::Error) -> ReadError {
    unreadable(format!("cargo-nextest did not start: {error}"))
}

struct Asked<'held> {
    folder: &'held Path,
    own: &'held Path,
    targets: &'held Targets,
}

/// nextest as the gate asks it, building apart in the product's own target. It
/// is started by its own name, so that no alias of Cargo stands for it.
fn nextest(asked: Asked<'_>) -> Result<Command, ReadError> {
    let Asked {
        folder,
        own,
        targets,
    } = asked;
    let config = folder.join("nextest.toml");
    fs::write(&config, configured(&folder.join("store")))?;
    let target = Metadata::of(own)?.folder("target_directory")?;
    let mut cargo = Command::new("cargo-nextest");
    cargo.args(ARGUMENTS).arg("--config-file").arg(&config);
    cargo.arg("--target-dir").arg(target.join(APART));
    cargo.arg("--package").arg(&targets.package);
    cargo.args(targets.levels.keys().flat_map(|name| ["--test", name]));
    for name in inherited() {
        cargo.env_remove(name);
    }
    Ok(cargo)
}

fn inherited() -> impl Iterator<Item = OsString> {
    let names = std::env::vars_os().map(|variable| variable.0);
    names.filter(|name| name.to_string_lossy().starts_with(INHERITED))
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

struct Ran<'held> {
    output: Output,
    product: &'held str,
}

/// Why no report was written, when the run did not get to write one.
fn reported(ran: Ran<'_>) -> Result<(), ReadError> {
    let Ran { output, product } = ran;
    if REPORTED.contains(&output.status.code()) {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&output.stderr);
    let mut errors = said.lines().filter(|line| line.starts_with("error"));
    let cause = errors.next().unwrap_or(said.trim());
    let failed = format!("the tests of {product}Cargo.toml did not run: {cause}");
    Err(unreadable(failed))
}
