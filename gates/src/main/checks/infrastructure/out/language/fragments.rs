//! The source, and what each macro in it is given: a macro body is not parsed
//! as code, so it is parsed again on its own.

use super::recognition::is_in_test;
use super::syntax::{Source, descendants};
use crate::checks::domain::shared::ReadError;
use tree_sitter::{Node, Parser, Tree};

pub(super) struct Fragment {
    pub tree: Tree,
    pub code: String,
    pub at: Start,
    /// Whether a test function opens it.
    pub tested: bool,
}

/// Where code starts in the source.
#[derive(Clone, Copy, Default)]
pub(super) struct Start {
    pub row: usize,
    pub byte: usize,
}

/// Code to parse, and where it starts in the source.
struct Body<'held> {
    code: &'held str,
    at: Start,
    tested: bool,
}

/// The whole source first.
pub(super) fn fragments(code: &str) -> Result<Vec<Fragment>, ReadError> {
    let mut found = vec![parsed(Body {
        code,
        at: Start::default(),
        tested: false,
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
    let Body { code, at, tested } = asked;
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
        at,
        tested,
    })
}

/// What stands between the delimiters of each macro of the fragment.
fn macros(fragment: &Fragment) -> Result<Vec<Fragment>, ReadError> {
    let nodes = descendants(fragment.tree.root_node()).into_iter();
    let bodies = nodes.filter(|node| is_body(*node));
    let inner = bodies.filter_map(|node| opened(Opened { node, fragment }));
    inner.collect()
}

struct Opened<'held> {
    node: Node<'held>,
    fragment: &'held Fragment,
}

fn opened(body: Opened<'_>) -> Option<Result<Fragment, ReadError>> {
    let Opened { node, fragment } = body;
    let between = node.start_byte() + 1..node.end_byte().saturating_sub(1);
    let at = Start {
        row: fragment.at.row + node.start_position().row,
        byte: fragment.at.byte + between.start,
    };
    let code = &fragment.code;
    let tested = fragment.tested || is_in_test(Source { node, code });
    let code = code.get(between)?;
    Some(parsed(Body { code, at, tested }))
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
