//! Runs a query of the adapter over the source and its macro bodies.

use super::fragments::{Fragment, is_inside_macro};
use crate::checks::domain::shared::ReadError;
use tree_sitter::{Node, Query, QueryCursor, StreamingIterator};

pub(super) struct Captured<'tree> {
    /// The name of the capture.
    pub name: String,
    pub node: Node<'tree>,
    pub fragment: &'tree Fragment,
}

impl<'tree> Captured<'tree> {
    pub fn source(&self) -> (Node<'tree>, &'tree str) {
        (self.node, &self.fragment.code)
    }

    pub fn line(&self) -> usize {
        self.fragment.row + self.node.start_position().row + 1
    }
}

/// What the query captures, each node once: a macro body in its own fragment.
pub(super) fn captured<'tree>(
    asked: (&str, &'tree [Fragment]),
) -> Result<Vec<Captured<'tree>>, ReadError> {
    let (written, fragments) = asked;
    let query = Query::new(&tree_sitter_rust::LANGUAGE.into(), written);
    let query = query.map_err(|error| ReadError {
        message: error.to_string(),
    })?;
    let found = fragments
        .iter()
        .flat_map(|fragment| run((&query, fragment)));
    Ok(found.collect())
}

fn run<'tree>(asked: (&Query, &'tree Fragment)) -> Vec<Captured<'tree>> {
    let (query, fragment) = asked;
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
