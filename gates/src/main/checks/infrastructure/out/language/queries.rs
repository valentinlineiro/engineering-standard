//! Runs a query of the adapter over the source and its macro bodies.

use super::fragments::{Fragment, is_inside_macro};
use super::syntax::Source;
use crate::checks::domain::shared::ReadError;
use tree_sitter::{Node, Query, QueryCursor, StreamingIterator};

pub(super) struct Captured<'tree> {
    /// The name of the capture.
    pub name: String,
    pub node: Node<'tree>,
    pub fragment: &'tree Fragment,
}

impl<'tree> Captured<'tree> {
    pub fn source(&self) -> Source<'tree> {
        Source {
            node: self.node,
            code: &self.fragment.code,
        }
    }

    pub fn line(&self) -> usize {
        self.fragment.at.row + self.node.start_position().row + 1
    }
}

pub(super) struct Searched<'tree> {
    pub(super) written: &'tree str,
    pub(super) fragments: &'tree [Fragment],
}

/// What the query captures, each node once: a macro body in its own fragment.
pub(super) fn captured<'tree>(asked: Searched<'tree>) -> Result<Vec<Captured<'tree>>, ReadError> {
    let Searched { written, fragments } = asked;
    let query = Query::new(&tree_sitter_rust::LANGUAGE.into(), written);
    let query = query.map_err(|error| ReadError {
        message: error.to_string(),
    })?;
    let found = fragments.iter().flat_map(|fragment| {
        run(Running {
            query: &query,
            fragment,
        })
    });
    Ok(found.collect())
}

struct Running<'query, 'tree> {
    query: &'query Query,
    fragment: &'tree Fragment,
}

fn run<'tree>(asked: Running<'_, 'tree>) -> Vec<Captured<'tree>> {
    let Running { query, fragment } = asked;
    let mut cursor = QueryCursor::new();
    let root = fragment.tree.root_node();
    let mut matches = cursor.matches(query, root, fragment.code.as_bytes());
    let mut found = Vec::new();
    while let Some(matched) = matches.next() {
        let outside = matched.captures().iter();
        let outside = outside.filter(|capture| !is_inside_macro(capture.node));
        found.extend(outside.map(|capture| Captured {
            name: query.capture_names()[capture.index as usize].to_string(),
            node: capture.node,
            fragment,
        }));
    }
    found
}
