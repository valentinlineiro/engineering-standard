//! What DEM-1, OCP-1 and FUN-1 judge, read in the source and its macro bodies.

use super::chains::chains;
use super::dispatch::{branches, variants};
use super::fragments::Fragment;
use super::handling::handling;
use super::syntax::{Source, descendants};
use crate::checks::domain::product::{Branching, Mark};
use tree_sitter::Node;

/// A node with the fragment that holds it.
#[derive(Clone, Copy)]
pub(super) struct Found<'held> {
    pub node: Node<'held>,
    pub fragment: &'held Fragment,
}

impl<'held> Found<'held> {
    pub fn source(self) -> Source<'held> {
        Source {
            node: self.node,
            code: &self.fragment.code,
        }
    }

    pub fn line(self) -> usize {
        self.fragment.at.row + self.node.start_position().row + 1
    }

    pub fn mark(self, text: &str) -> Mark {
        Mark {
            line: self.line(),
            text: text.to_string(),
        }
    }
}

pub(super) fn branching(fragments: &[Fragment]) -> Branching {
    let nodes: Vec<Found<'_>> = fragments.iter().flat_map(found).collect();
    Branching {
        chains: nodes.iter().copied().filter_map(chains).collect(),
        branches: nodes.iter().copied().filter_map(branches).collect(),
        variants: nodes.iter().copied().flat_map(variants).collect(),
        handling: nodes.iter().copied().filter_map(handling).collect(),
    }
}

fn found(fragment: &Fragment) -> impl Iterator<Item = Found<'_>> {
    let nodes = descendants(fragment.tree.root_node()).into_iter();
    nodes.map(move |node| Found { node, fragment })
}
