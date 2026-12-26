//! The arguments of a macro call, told apart by its commas.

use super::syntax::children;
use std::ops::Range;
use tree_sitter::Node;

/// What may stand before the bar that opens the parameters of a closure.
const BEFORE: &[&str] = &["move", "&", "mutable_specifier"];

pub(super) struct Argument {
    pub bytes: Range<usize>,
    pub row: usize,
}

/// The arguments read so far, and the one being read.
#[derive(Default)]
struct Split {
    found: Vec<Argument>,
    open: Option<Argument>,
    /// Inside the parameters of a closure, whose commas cut nothing.
    bars: bool,
}

/// What stands between the commas of the outermost level.
pub(super) fn arguments(body: Node<'_>) -> Vec<Argument> {
    let parts = children(body);
    let inner = parts.get(1..parts.len().saturating_sub(1));
    let mut split = Split::default();
    for token in inner.unwrap_or_default() {
        split.read(*token);
    }
    split.found.extend(split.open.take());
    split.found
}

impl Split {
    fn read(&mut self, token: Node<'_>) {
        if token.kind() == "," && !self.bars {
            self.found.extend(self.open.take());
            return;
        }
        if token.kind() == "|" && (self.bars || self.opens(token)) {
            self.bars = !self.bars;
        }
        let open = self.open.get_or_insert_with(|| Argument {
            bytes: token.start_byte()..token.end_byte(),
            row: token.start_position().row,
        });
        open.bytes.end = token.end_byte();
    }

    /// A bar that starts an argument opens a closure; any other is an operator.
    fn opens(&self, pipe: Node<'_>) -> bool {
        let before = pipe.prev_sibling().map(|node| node.kind());
        self.open.is_none() || before.is_some_and(|kind| BEFORE.contains(&kind))
    }
}
