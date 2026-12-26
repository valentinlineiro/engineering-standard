//! The lexical tokens of a source, for duplication: comments left out and
//! values read as equal.

use super::syntax::{Source, children, text};
use crate::checks::domain::product::Token;
use tree_sitter::Node;

const COMMENTS: &[&str] = &["line_comment", "block_comment"];
const TEXTS: &[&str] = &["string_literal", "raw_string_literal", "char_literal"];
const NUMBERS: &[&str] = &["integer_literal", "float_literal"];

pub(super) fn tokens(root: Source<'_>) -> Vec<Token> {
    let Source { node, code } = root;
    let mut pending = vec![node];
    let mut found = Vec::new();
    while let Some(node) = pending.pop() {
        if COMMENTS.contains(&node.kind()) {
            continue;
        }
        match written(Source { node, code }) {
            Some(token) => found.push(token),
            None => pending.extend(children(node).into_iter().rev()),
        }
    }
    found
}

/// The token the node is, when it is one.
fn written(source: Source<'_>) -> Option<Token> {
    let node = source.node;
    let value = value(node);
    let atom = node.child_count() == 0 || node.kind() == "lifetime";
    let leaf = atom && node.end_byte() > node.start_byte();
    let said = value.or_else(|| leaf.then(|| text(source)))?;
    Some(Token {
        text: said.to_string(),
        line: node.start_position().row + 1,
    })
}

/// What stands for any value of the node's kind.
fn value<'held>(node: Node<'_>) -> Option<&'held str> {
    let kind = node.kind();
    let text = TEXTS.contains(&kind).then_some("\"");
    text.or_else(|| NUMBERS.contains(&kind).then_some("0"))
}
