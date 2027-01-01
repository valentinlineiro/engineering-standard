//! LOOP-4: a fix is seen by a test it cites.

use super::cited::Cited;
use super::rerun::{Fix, Rerun};
use super::{Change, Declaration, Finding, Outcome, Parts, Recorded};
use crate::checks::domain::shared::{ReadError, Report, is_fixture, rooted, unreadable};
use std::collections::BTreeSet;

const UNSEEN: &str = "no cited test fails on the base code by an assertion or a panic in that code";

/// A change and how the tests of a product run without its fix.
pub struct Unfixing<'held, Tests> {
    pub change: &'held Change,
    pub rerun: Tests,
}

/// LOOP-4, on the one record of the change.
pub fn unseen<Tests>(asked: Unfixing<'_, Tests>) -> Result<Report, ReadError>
where
    Tests: Fn(Fix<'_>) -> Result<Rerun, ReadError>,
{
    let Unfixing { change, rerun } = asked;
    let parts = &change.parts;
    let Some(due) = due(parts)? else {
        return Ok(Report::default());
    };
    let reruns = reruns(Reruns {
        parts,
        restored: &due.restored,
        rerun,
    })?;
    let declaration = due.declaration;
    Ok(judged(Judged {
        declaration,
        reruns,
    }))
}

/// A fix of production code: its record and the folders it touches.
struct Due<'held> {
    declaration: &'held Declaration,
    restored: Vec<String>,
}

/// None when the change fixes no defect in production code.
fn due(parts: &Parts) -> Result<Option<Due<'_>>, ReadError> {
    let declaration = only(parts)?;
    let restored = production(parts);
    let fixes = declaration.claims.defect && !restored.is_empty();
    Ok(fixes.then_some(Due {
        declaration,
        restored,
    }))
}

struct Reruns<'held, Tests> {
    parts: &'held Parts,
    restored: &'held [String],
    rerun: Tests,
}

/// The run of each product the record cites.
fn reruns<Tests>(asked: Reruns<'_, Tests>) -> Result<Vec<Without>, ReadError>
where
    Tests: Fn(Fix<'_>) -> Result<Rerun, ReadError>,
{
    let Reruns {
        parts,
        restored,
        rerun,
    } = asked;
    let levels = &levels(parts);
    let products = Recorded::new(parts).cited().into_iter();
    let reruns = products.map(without(Restoring {
        restored,
        levels,
        rerun,
    }));
    reruns.collect()
}

/// The levels of the tests a change record cites.
fn levels(parts: &Parts) -> Vec<String> {
    let declarations = parts.records.declarations.iter();
    let done = declarations.flat_map(|declaration| &declaration.claims.done);
    let cited = done.filter_map(|criterion| Cited::of(&criterion.evidence).level());
    cited.collect::<BTreeSet<_>>().into_iter().collect()
}

fn only(parts: &Parts) -> Result<&Declaration, ReadError> {
    let [declaration] = parts.records.declarations.as_slice() else {
        return Err(unreadable("no change record says whether this is a fix"));
    };
    Ok(declaration)
}

struct Restoring<'held, Tests> {
    restored: &'held [String],
    levels: &'held [String],
    rerun: Tests,
}

/// The run of the tests of one product without the fix.
fn without<Tests>(restoring: Restoring<'_, Tests>) -> impl Fn(String) -> Result<Without, ReadError>
where
    Tests: Fn(Fix<'_>) -> Result<Rerun, ReadError>,
{
    let Restoring {
        restored,
        levels,
        rerun,
    } = restoring;
    move |product| {
        let done = rerun(Fix {
            product: &product,
            restored,
            levels,
        });
        done.map(|rerun| Without { product, rerun })
    }
}

/// The folders of production code the change touches.
fn production(parts: &Parts) -> Vec<String> {
    let paths = parts.paths.iter().filter(|path| !is_fixture(path));
    let roots = paths.filter_map(|path| rooted(path)("src/main/"));
    let own = roots.map(|found| found.0).filter(|root| is_product(root));
    let folders: BTreeSet<String> = own.map(|root| format!("{root}src/main")).collect();
    folders.into_iter().collect()
}

/// A `src/main` inside the sources or the fixtures of a product is none.
fn is_product(root: &str) -> bool {
    let inside = |marker| rooted(root)(marker).is_some();
    !inside("src/") && !inside("fixtures/")
}

struct Without {
    product: String,
    rerun: Rerun,
}

struct Judged<'held> {
    declaration: &'held Declaration,
    reruns: Vec<Without>,
}

fn judged(judged: Judged<'_>) -> Report {
    let Judged {
        declaration,
        reruns,
    } = judged;
    let unbuilt = reruns.iter().find(|held| held.rerun.unbuilt.is_some());
    let unheld = unbuilt.map(unheld);
    let ran: Vec<Outcome> = reruns.into_iter().flat_map(|held| held.rerun.ran).collect();
    let mut done = declaration.claims.done.iter();
    if done.any(|criterion| Cited::of(&criterion.evidence).sees(&ran)) {
        return Report::default();
    }
    let message = unheld.unwrap_or_else(|| UNSEEN.to_string());
    let path = declaration.path.as_str();
    Report {
        violations: vec![Finding { path, message }.under("LOOP-4")],
    }
}

fn unheld(held: &Without) -> String {
    let product = &held.product;
    let cause = held.rerun.unbuilt.as_deref().unwrap_or_default();
    format!(
        "the tests of {product}Cargo.toml do not build on the base code: {cause} \
         (a test can use only what the base already had)"
    )
}
