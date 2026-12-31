//! MOD-1: the modules that depend on each other, directly or through others.

use super::Unit;
use crate::checks::domain::shared::{Finding, Violation};
use std::collections::BTreeSet;

const RULE: &str = "MOD-1";

/// A unit of one module depending on another.
pub(super) struct Edge<'held> {
    pub unit: &'held Unit,
    pub from: Module<'held>,
    pub to: Module<'held>,
}

/// A module by the folder of its product and its name.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Module<'held> {
    pub root: &'held str,
    pub name: &'held str,
}

/// Each dependency that its target leads back from.
pub(super) fn cycles(edges: &[Edge<'_>]) -> Vec<Violation> {
    let looped = edges.iter().filter(|edge| Walk { edges, edge }.returns());
    let violations = looped.map(|Edge { unit, from, to }| {
        let (from, to) = (from.name, to.name);
        let message = format!("modules {from} and {to} depend on each other");
        let path = &unit.path;
        Finding { path, message }.under(RULE)
    });
    violations.collect()
}

struct Walk<'held> {
    edges: &'held [Edge<'held>],
    edge: &'held Edge<'held>,
}

impl Walk<'_> {
    /// Whether the target of the edge leads back to its source.
    fn returns(&self) -> bool {
        let mut seen = BTreeSet::new();
        let mut pending = vec![self.edge.to];
        while let Some(reached) = pending.pop() {
            if seen.insert(reached) {
                pending.extend(self.beyond(reached));
            }
        }
        seen.contains(&self.edge.from)
    }

    fn beyond(&self, module: Module<'_>) -> impl Iterator<Item = Module<'_>> {
        let edges = self.edges.iter();
        let out = edges.filter(move |edge| edge.from == module);
        out.map(|edge| edge.to)
    }
}
