//! Which type implements the code at a byte of the source. Found once, in the
//! source and its macro bodies: a macro body has no `impl` around it.

use super::branching::Found;
use super::syntax::{Source, last_segment, text};
use std::ops::Range;
use tree_sitter::Node;

struct Block {
    bytes: Range<usize>,
    owner: String,
}

pub(super) struct Owners {
    blocks: Vec<Block>,
}

impl Owners {
    pub fn of(nodes: &[Found<'_>]) -> Self {
        let blocks = nodes.iter().copied().filter_map(block);
        Self {
            blocks: blocks.collect(),
        }
    }

    /// The type of the innermost implementation around the node.
    pub fn around(&self, found: Found<'_>) -> Option<&str> {
        let byte = found.byte();
        let holding = self.blocks.iter();
        let holding = holding.filter(|block| block.bytes.contains(&byte));
        let innermost = holding.min_by_key(|block| block.bytes.len());
        innermost.map(|block| block.owner.as_str())
    }
}

fn block(found: Found<'_>) -> Option<Block> {
    let written = found.node.child_by_field_name("type");
    let written = written.filter(|_| found.node.kind() == "impl_item")?;
    let code = found.source().code;
    let node = referenced(written);
    let start = found.byte();
    Some(Block {
        bytes: start..start + found.node.byte_range().len(),
        owner: bare(text(Source { node, code })).to_string(),
    })
}

/// The type behind the references.
fn referenced(written: Node<'_>) -> Node<'_> {
    let layers = std::iter::successors(Some(written), |node| behind(*node));
    layers.last().unwrap_or(written)
}

fn behind(node: Node<'_>) -> Option<Node<'_>> {
    let reference = node.kind() == "reference_type";
    reference.then(|| node.child_by_field_name("type"))?
}

/// The last name of a path, without its generics.
pub(super) fn bare(written: &str) -> &str {
    let name = written.split('<').next().unwrap_or_default();
    last_segment(name.trim_end_matches("::"))
}
