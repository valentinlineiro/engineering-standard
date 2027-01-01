//! Cargo, asked where a product builds and what Clippy says of it.

use super::copy::Copy;
use super::place::{Held, inside};
use super::report;
use crate::checks::domain::shared::{ReadError, unreadable};
use crate::checks::infrastructure::out::metadata::Metadata;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Every target, and no lint of the product stops the build.
const LINTS: [&str; 10] = [
    "clippy",
    "--all-targets",
    "--quiet",
    "--message-format=json",
    "--",
    "--cap-lints=warn",
    "--allow=clippy::all",
    "--force-warn=clippy::disallowed_methods",
    "--force-warn=clippy::let_underscore_must_use",
    "--force-warn=unused_must_use",
];
/// The gate's own folder in the product's target: what is built of the staged
/// content must not pass for what is built of the working tree.
const APART: &str = "gate";

/// A product of the copy and the repository it is a copy of.
pub(super) struct Compiled<'held> {
    pub copy: &'held Copy,
    pub root: &'held Path,
    pub product: &'held str,
}

/// What Clippy says, and the folder of the copy its paths start at.
pub(super) struct Reported {
    pub text: String,
    pub base: PathBuf,
}

/// What Clippy reports, built under the product's own target.
pub(super) fn reported(asked: Compiled<'_>) -> Result<Reported, ReadError> {
    let Compiled {
        copy,
        root,
        product,
    } = asked;
    let tree = copy.tree().canonicalize()?;
    let staged = tree.join(product);
    let own = &root.join(product);
    let mut cargo = clippy(Building { copy, own })?;
    cargo.current_dir(&staged);
    let output = cargo.output()?;
    let text = checked(Built { output, product })?;
    let path = &Metadata::of(&staged)?.folder("workspace_root")?;
    let base = inside(Held { path, tree: &tree })?;
    Ok(Reported { text, base })
}

struct Building<'held> {
    copy: &'held Copy,
    own: &'held Path,
}

/// Clippy as the gate asks it, building apart in the product's own target.
fn clippy(asked: Building<'_>) -> Result<Command, ReadError> {
    let Building { copy, own } = asked;
    let target = Metadata::of(own)?.folder("target_directory")?;
    let mut cargo = Command::new("cargo");
    cargo.args(LINTS).env("CLIPPY_CONF_DIR", copy.config());
    cargo.env("CARGO_TARGET_DIR", target.join(APART));
    Ok(cargo)
}

struct Built<'held> {
    output: Output,
    product: &'held str,
}

/// The report of a build that passed, or why the product does not compile.
fn checked(built: Built<'_>) -> Result<String, ReadError> {
    let Built { output, product } = built;
    let report = String::from_utf8(output.stdout)?;
    if output.status.success() {
        return Ok(report);
    }
    let errors = report::errors(&report)?;
    let said = String::from_utf8_lossy(&output.stderr);
    let cause = errors.first().map_or(said.trim(), String::as_str);
    let failed = format!("{product}Cargo.toml does not compile: {cause}");
    Err(unreadable(failed))
}
