//! One run of the tests of a product.

use super::command::{self, Asked};
use super::junit::{self, Report, Root};
use super::refused::{Cloned, refused};
use super::targets::{self, Targets};
use crate::checks::domain::change::{Outcome, Rerun};
use crate::checks::domain::shared::{ReadError, unreadable};
use crate::checks::infrastructure::out::persistence::git::Git;
use crate::checks::infrastructure::out::scratch::Scratch;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

/// The gate's own folder in the product's target, shared with Clippy.
pub(super) const APART: &str = "gate";
/// Where a run without a fix builds. Cargo tells what to rebuild by the time of
/// a file, and a clock that steps back would keep what the run with the fix built.
pub(super) const UNFIXED: &str = "gate-unfixed";
/// The exit statuses of a run that wrote its report: all passed, or some failed.
const REPORTED: [Option<i32>; 2] = [Some(0), Some(100)];
/// The exit status of a run whose tests did not build.
const UNBUILT: Option<i32> = Some(101);
pub(super) struct Run<'held> {
    pub scratch: &'held Scratch,
    pub root: &'held Path,
    pub product: &'held str,
    pub building: Building<'held>,
}

/// Where a run builds, under the product's target, and the levels it runs.
pub(super) struct Building<'held> {
    pub apart: &'held str,
    pub levels: &'held [String],
}

/// What the tests of the committed product did.
pub(super) fn outcomes(run: Run<'_>) -> Result<Vec<Outcome>, ReadError> {
    cloned(&run)?;
    let product = run.product;
    let Rerun { ran, unbuilt } = self::ran(run)?;
    let failed = |cause| format!("the tests of {product}Cargo.toml did not run: {cause}");
    unbuilt.map_or(Ok(ran), |cause| Err(unreadable(failed(cause))))
}

/// A clone of the committed tree, where the run happens.
pub(super) fn cloned(run: &Run<'_>) -> Result<PathBuf, ReadError> {
    let tree = run.scratch.folder().join("tree");
    let cloned = tree.display().to_string();
    Git(run.root).output(&["clone", "--quiet", ".", &cloned])?;
    Ok(tree)
}

/// The run of the tests on the clone as it is.
pub(super) fn ran(run: Run<'_>) -> Result<Rerun, ReadError> {
    let tree = run.scratch.folder().join("tree");
    let product = run.product;
    refused(Cloned {
        tree: &tree,
        product,
    })?;
    let mut targets = targets::of(&tree.join(product))?;
    let levels = run.building.levels;
    targets.roots.retain(|_, root| levels.contains(&root.level));
    if targets.roots.is_empty() {
        return Ok(built(Vec::new()));
    }
    tested(Tested { run, targets })
}

struct Tested<'held> {
    run: Run<'held>,
    targets: Targets,
}

/// The run of the named targets, and what its report tells.
fn tested(tested: Tested<'_>) -> Result<Rerun, ReadError> {
    let Tested { run, targets } = tested;
    let folder = run.scratch.folder();
    let product = run.product;
    let output = command::spawned(Asked {
        run: &run,
        targets: &targets,
    })?;
    let unbuilt = unbuilt(Ran { output, product })?;
    if unbuilt.is_some() {
        let ran = Vec::new();
        return Ok(Rerun { ran, unbuilt });
    }
    let roots = &targets.roots;
    written(Written {
        folder,
        product,
        roots,
    })
}

struct Written<'held> {
    folder: &'held Path,
    product: &'held str,
    roots: &'held BTreeMap<String, Root>,
}

/// What the report of a run that ran tells.
fn written(written: Written<'_>) -> Result<Rerun, ReadError> {
    let Written {
        folder,
        product,
        roots,
    } = written;
    let xml = &fs::read_to_string(folder.join("store/gate/junit.xml"))?;
    junit::outcomes(Report {
        product,
        xml,
        roots,
    })
    .map(built)
}

fn built(ran: Vec<Outcome>) -> Rerun {
    Rerun { ran, unbuilt: None }
}

struct Ran<'held> {
    output: Output,
    product: &'held str,
}

/// Why the tests did not build; an error when no report was written for
/// another reason.
fn unbuilt(ran: Ran<'_>) -> Result<Option<String>, ReadError> {
    let Ran { output, product } = ran;
    let status = output.status.code();
    if REPORTED.contains(&status) {
        return Ok(None);
    }
    let said = String::from_utf8_lossy(&output.stderr);
    let mut errors = said.lines().filter(|line| line.starts_with("error"));
    let cause = errors.next().unwrap_or(said.trim()).to_string();
    if status == UNBUILT {
        return Ok(Some(cause));
    }
    let failed = format!("the tests of {product}Cargo.toml did not run: {cause}");
    Err(unreadable(failed))
}
