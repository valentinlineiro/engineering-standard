//! The source, and what each macro in it is given: a macro body is not parsed
//! as code, so it is parsed again on its own.

use super::arguments::{Argument, arguments};
use super::queries::Macros;
use super::recognition::is_in_test;
use super::syntax::{Source, descendants};
use crate::checks::domain::shared::{ReadError, unreadable};
use std::cell::OnceCell;
use std::ops::Range;
use tree_sitter::{LanguageError, Node, Parser, Tree};

pub(super) struct Fragment {
    pub tree: Tree,
    pub code: String,
    pub at: Start,
    /// Its outermost token trees, found when a query first asks.
    pub hidden: OnceCell<Macros>,
}

/// Where code starts in the source, and what opens it there.
#[derive(Clone, Copy, Default)]
pub(super) struct Start {
    pub row: usize,
    pub byte: usize,
    /// Whether a test function opens it.
    pub tested: bool,
}

/// Code to parse, and where it starts in the source.
struct Body<'held> {
    code: &'held str,
    at: Start,
}

/// The whole source first.
pub(super) fn fragments(code: &str) -> Result<Vec<Fragment>, ReadError> {
    let mut found = vec![parsed(Body {
        code,
        at: Start::default(),
    })?];
    let mut at = 0;
    while let Some(outer) = found.get(at) {
        let inner = macros(outer)?;
        found.extend(inner);
        at += 1;
    }
    Ok(found)
}

/// The source as one fragment, its macros unread.
pub(super) fn whole(code: &str) -> Result<Fragment, ReadError> {
    parsed(Body {
        code,
        at: Start::default(),
    })
}

fn parsed(asked: Body<'_>) -> Result<Fragment, ReadError> {
    let Body { code, at } = asked;
    let failed = |message: &str| ReadError {
        message: message.to_string(),
    };
    let mut parser = Parser::new();
    let grammar = tree_sitter_rust::LANGUAGE.into();
    loaded(parser.set_language(&grammar))?;
    let tree = parser.parse(code, None);
    Ok(Fragment {
        tree: tree.ok_or_else(|| failed("the source was not parsed"))?,
        code: code.to_string(),
        at,
        hidden: OnceCell::new(),
    })
}

fn loaded(grammar: Result<(), LanguageError>) -> Result<(), ReadError> {
    grammar.map_err(unreadable)
}

/// What stands between the delimiters of each macro of the fragment.
fn macros(fragment: &Fragment) -> Result<Vec<Fragment>, ReadError> {
    let nodes = descendants(fragment.tree.root_node()).into_iter();
    let bodies = nodes.filter(|node| is_body(*node));
    let inner = bodies.map(|node| read(Opened { node, fragment }));
    let inner: Result<Vec<_>, _> = inner.collect();
    Ok(inner?.into_iter().flatten().collect())
}

#[derive(Clone, Copy)]
struct Opened<'held> {
    node: Node<'held>,
    fragment: &'held Fragment,
}

/// Bytes of a fragment to parse on their own.
struct Cut<'held> {
    bytes: Range<usize>,
    row: usize,
    body: &'held Opened<'held>,
}

/// The body as a whole, or each argument of a call that does not parse whole.
fn read(body: Opened<'_>) -> Result<Vec<Fragment>, ReadError> {
    let node = body.node;
    let whole = cut(Cut {
        bytes: node.start_byte() + 1..node.end_byte().saturating_sub(1),
        row: node.start_position().row,
        body: &body,
    })?;
    let call = !body.fragment.code[node.start_byte()..].starts_with('{');
    let broken = whole.iter().any(|found| found.tree.root_node().has_error());
    let arguments = arguments(node);
    if call && broken && arguments.len() > 1 {
        return apart(Apart { arguments, body });
    }
    Ok(whole.into_iter().collect())
}

struct Apart<'held> {
    arguments: Vec<Argument>,
    body: Opened<'held>,
}

fn apart(asked: Apart<'_>) -> Result<Vec<Fragment>, ReadError> {
    let Apart { arguments, body } = asked;
    let cuts = arguments.into_iter().map(|argument| {
        cut(Cut {
            bytes: argument.bytes,
            row: argument.row,
            body: &body,
        })
    });
    let found: Result<Vec<_>, _> = cuts.collect();
    Ok(found?.into_iter().flatten().collect())
}

fn cut(asked: Cut<'_>) -> Result<Option<Fragment>, ReadError> {
    let Cut { bytes, row, body } = asked;
    let Opened { node, fragment } = *body;
    let code = &fragment.code;
    let at = Start {
        row: fragment.at.row + row,
        byte: fragment.at.byte + bytes.start,
        tested: fragment.at.tested || is_in_test(Source { node, code }),
    };
    let code = code.get(bytes);
    let parsed = code.map(|code| parsed(Body { code, at }));
    parsed.transpose()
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
