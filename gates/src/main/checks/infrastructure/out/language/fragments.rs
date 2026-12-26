//! The source, and what each macro in it is given: a macro body is not parsed
//! as code, so it is parsed again on its own.

use super::syntax::descendants;
use crate::checks::domain::shared::ReadError;
use tree_sitter::{Node, Parser, Tree};

pub(super) struct Fragment {
    pub tree: Tree,
    pub code: String,
    /// Where it starts in the source.
    pub row: usize,
    pub byte: usize,
}

/// Code to parse, and where it starts in the source.
struct Body<'held> {
    code: &'held str,
    row: usize,
    byte: usize,
}

/// The whole source first.
pub(super) fn fragments(code: &str) -> Result<Vec<Fragment>, ReadError> {
    let mut found = vec![parsed(Body {
        code,
        row: 0,
        byte: 0,
    })?];
    let mut at = 0;
    while let Some(outer) = found.get(at) {
        let inner = macros(outer)?;
        found.extend(inner);
        at += 1;
    }
    Ok(found)
}

fn parsed(asked: Body<'_>) -> Result<Fragment, ReadError> {
    let Body { code, row, byte } = asked;
    let failed = |message: &str| ReadError {
        message: message.to_string(),
    };
    let mut parser = Parser::new();
    let grammar = tree_sitter_rust::LANGUAGE.into();
    let loaded = parser.set_language(&grammar);
    loaded.map_err(|error| failed(&error.to_string()))?;
    let tree = parser.parse(code, None);
    Ok(Fragment {
        tree: tree.ok_or_else(|| failed("the source was not parsed"))?,
        code: code.to_string(),
        row,
        byte,
    })
}

/// What stands between the delimiters of each macro of the fragment.
fn macros(fragment: &Fragment) -> Result<Vec<Fragment>, ReadError> {
    let nodes = descendants(fragment.tree.root_node()).into_iter();
    let bodies = nodes.filter(|node| is_body(*node));
    let inner = bodies.filter_map(|body| {
        let between = body.start_byte() + 1..body.end_byte().saturating_sub(1);
        let (row, byte) = (
            fragment.row + body.start_position().row,
            fragment.byte + between.start,
        );
        let code = fragment.code.get(between)?;
        Some(parsed(Body { code, row, byte }))
    });
    inner.collect()
}

/// The outermost tokens of a macro: what an attribute takes is no code.
fn is_body(node: Node<'_>) -> bool {
    let parent = node.parent();
    let argument = parent.is_some_and(|parent| parent.kind() == "attribute");
    node.kind() == "token_tree" && !argument && !is_inside_macro(node)
}

pub(super) fn is_inside_macro(node: Node<'_>) -> bool {
    let mut above = std::iter::successors(node.parent(), Node::parent);
    above.any(|parent| parent.kind() == "token_tree")
}
