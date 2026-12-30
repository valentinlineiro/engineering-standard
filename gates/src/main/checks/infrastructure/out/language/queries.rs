//! Runs a query of the adapter over the source and its macro bodies.

use super::fragments::Fragment;
use super::syntax::{Source, descendants};
use crate::checks::domain::shared::{ReadError, unreadable};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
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
    let query = compiled(written)?;
    let found = fragments.iter().flat_map(|fragment| {
        run(Running {
            query: &query,
            fragment,
        })
    });
    Ok(found.collect())
}

/// Compiling a query costs more than running it over a file: each is compiled
/// once and kept.
static COMPILED: LazyLock<Mutex<HashMap<String, Arc<Query>>>> = LazyLock::new(Mutex::default);

fn compiled(written: &str) -> Result<Arc<Query>, ReadError> {
    let mut queries = kept();
    if let Some(query) = queries.get(written) {
        return Ok(Arc::clone(query));
    }
    let query = Arc::new(built(written)?);
    queries.insert(written.to_string(), Arc::clone(&query));
    Ok(query)
}

/// The compiled queries: a thread that stopped left nothing half written.
fn kept() -> MutexGuard<'static, HashMap<String, Arc<Query>>> {
    COMPILED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn built(written: &str) -> Result<Query, ReadError> {
    Query::new(&tree_sitter_rust::LANGUAGE.into(), written).map_err(unreadable)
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
    let macros = Macros::of(fragment);
    let mut found = Vec::new();
    while let Some(matched) = matches.next() {
        let outside = matched.captures().iter();
        let outside = outside.filter(|capture| !macros.hold(capture.node));
        found.extend(outside.map(|capture| Captured {
            name: query.capture_names()[capture.index as usize].to_string(),
            node: capture.node,
            fragment,
        }));
    }
    found
}

/// The outermost token trees of a fragment, in source order. Found once: the
/// ancestors of a node cost too much to climb for every capture.
struct Macros {
    spans: Vec<Range<usize>>,
}

impl Macros {
    fn of(fragment: &Fragment) -> Self {
        let nodes = descendants(fragment.tree.root_node()).into_iter();
        let mut spans: Vec<Range<usize>> = Vec::new();
        for node in nodes.filter(|node| node.kind() == "token_tree") {
            if spans
                .last()
                .is_none_or(|last| last.end <= node.start_byte())
            {
                spans.push(node.byte_range());
            }
        }
        Self { spans }
    }

    /// Whether the node stands strictly inside one.
    fn hold(&self, node: Node<'_>) -> bool {
        let after = self
            .spans
            .partition_point(|span| span.start <= node.start_byte());
        let around = after.checked_sub(1).map(|at| &self.spans[at]);
        around.is_some_and(|span| {
            let itself = node.kind() == "token_tree" && node.byte_range() == *span;
            node.end_byte() <= span.end && !itself
        })
    }
}
