//! Runs a query of the adapter over a syntax tree.

use crate::checks::domain::shared::ReadError;
use tree_sitter::{Node, Query, QueryCursor, StreamingIterator};

/// The nodes the query captures, each under the name of its capture.
pub(super) fn captured<'tree>(
    asked: (&str, (Node<'tree>, &str)),
) -> Result<Vec<(String, Node<'tree>)>, ReadError> {
    let (written, (root, code)) = asked;
    let query = Query::new(&tree_sitter_rust::LANGUAGE.into(), written);
    let query = query.map_err(|error| ReadError {
        message: error.to_string(),
    })?;
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query, root, code.as_bytes());
    let mut found = Vec::new();
    while let Some(matched) = matches.next() {
        for capture in matched.captures() {
            let name = query.capture_names()[capture.index as usize];
            found.push((name.to_string(), capture.node));
        }
    }
    Ok(found)
}
