//! The comments of a source, and what stands around each.

use super::fragments::{Fragment, fragments};
use super::syntax::{Source, descendants, text};
use crate::checks::domain::product::{Around, Comment};
use crate::checks::domain::shared::ReadError;
use tree_sitter::Node;

const COMMENTS: [&str; 2] = ["line_comment", "block_comment"];
/// What a line of code ends in.
const CODE_ENDS: [char; 3] = [';', '{', '}'];

pub(super) fn comments(root: Source<'_>) -> Result<Vec<Comment>, ReadError> {
    let read = runs(root).into_iter().map(|run| comment(root.code)(run));
    read.collect()
}

/// Each comment as written, line comments on successive rows together.
fn runs(root: Source<'_>) -> Vec<Vec<Node<'_>>> {
    let Source { node, code } = root;
    let found = descendants(node).into_iter();
    let found = found.filter(|node| COMMENTS.contains(&node.kind()));
    let mut runs: Vec<Vec<Node<'_>>> = Vec::new();
    for node in found {
        let reads = |before: &Node<'_>| continues(*before)(Source { node, code });
        match runs.last_mut().filter(|run| run.last().is_some_and(reads)) {
            Some(run) => run.push(node),
            None => runs.push(vec![node]),
        }
    }
    runs
}

/// Whether the comment reads on from the one before: both alone on their rows.
fn continues(before: Node<'_>) -> impl Fn(Source<'_>) -> bool {
    move |found| {
        let Source { node, code } = found;
        let lines = before.kind() == COMMENTS[0] && node.kind() == COMMENTS[0];
        let next = before.start_position().row + 1 == node.start_position().row;
        let alone = [before, node]
            .iter()
            .all(|node| lead(Source { node: *node, code }).is_empty());
        lines && next && alone && is_documentation(before) == is_documentation(node)
    }
}

/// What stands before the node on its row.
fn lead(found: Source<'_>) -> &str {
    let Source { node, code } = found;
    let before = code.get(..node.start_byte()).unwrap_or_default();
    before.rsplit('\n').next().unwrap_or_default().trim()
}

fn is_documentation(node: Node<'_>) -> bool {
    node.child_by_field_name("doc").is_some()
}

/// The comment without its markers.
fn said(written: &str) -> &str {
    let body = written.strip_prefix("//").map(str::trim_end);
    let block = || {
        let body = written.strip_prefix("/*").unwrap_or(written);
        body.strip_suffix("*/").unwrap_or(body)
    };
    let body = body.unwrap_or_else(block);
    body.strip_prefix(['/', '!']).unwrap_or(body).trim()
}

fn comment<'held>(code: &'held str) -> impl Fn(Vec<Node<'held>>) -> Result<Comment, ReadError> {
    move |run| {
        let (first, last) = (run[0], run[run.len() - 1]);
        let said = run
            .iter()
            .map(|node| said(text(Source { node: *node, code })));
        let text = said.collect::<Vec<_>>().join("\n");
        Ok(Comment {
            line: first.start_position().row + 1,
            code: !is_documentation(first) && is_code(&text)?,
            around: around(code)((first, last)),
            text,
        })
    }
}

/// What a comment from the first of these nodes to the last stands in.
fn around<'held>(code: &'held str) -> impl Fn((Node<'held>, Node<'held>)) -> Around {
    move |(first, last)| {
        let lead = lead(Source { node: first, code });
        let next = lead.is_empty().then_some(Source { node: last, code });
        Around {
            follows_brace: lead.ends_with('}'),
            next: next.and_then(next_name),
        }
    }
}

/// A line ending as code does, and the whole parsing as items or statements.
fn is_code(written: &str) -> Result<bool, ReadError> {
    if !written.lines().any(|line| line.ends_with(CODE_ENDS)) {
        return Ok(false);
    }
    let items = parses(written)?;
    Ok(items || parses(&format!("fn f() {{\n{written}\n}}\n"))?)
}

fn parses(code: &str) -> Result<bool, ReadError> {
    let found = fragments(code)?;
    let clean = |fragment: &Fragment| !fragment.tree.root_node().has_error();
    Ok(found.first().is_some_and(clean))
}

/// The name of what is declared next, past comments and attributes.
fn next_name(found: Source<'_>) -> Option<String> {
    let Source { node, code } = found;
    let after = std::iter::successors(node.next_named_sibling(), Node::next_named_sibling);
    let mut after =
        after.skip_while(|node| COMMENTS.contains(&node.kind()) || node.kind() == "attribute_item");
    let name = after.next()?.child_by_field_name("name")?;
    Some(text(Source { node: name, code }).to_string())
}
