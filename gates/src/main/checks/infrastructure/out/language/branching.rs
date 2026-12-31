//! What DEM-1, OCP-1 and FUN-1 judge, read in the source and its macro bodies.

use super::chains::chains;
use super::dispatch::{Sought, branches};
use super::fragments::Fragment;
use super::handling::handling;
use super::owners::Owners;
use super::swallowing::{formatted, swallowed};
use super::syntax::{Source, descendants};
use super::variants::variants;
use crate::checks::domain::product::{Branching, Handling, Mark};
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

    /// Where the node starts in the source.
    pub fn byte(self) -> usize {
        self.fragment.at.byte + self.node.start_byte()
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
    let owners = &Owners::of(&nodes);
    let sought = nodes.iter().map(|&found| Sought { found, owners });
    Branching {
        chains: nodes.iter().copied().filter_map(chains).collect(),
        branches: sought.filter_map(branches).collect(),
        variants: nodes.iter().copied().flat_map(variants).collect(),
        handling: handled(&nodes),
    }
}

fn handled(nodes: &[Found<'_>]) -> Handling {
    Handling {
        crowded: nodes.iter().copied().filter_map(handling).collect(),
        swallowed: nodes.iter().copied().flat_map(swallowed).collect(),
        formatted: nodes.iter().copied().filter_map(formatted).collect(),
    }
}

fn found(fragment: &Fragment) -> impl Iterator<Item = Found<'_>> {
    let nodes = descendants(fragment.tree.root_node()).into_iter();
    nodes.map(move |node| Found { node, fragment })
}
