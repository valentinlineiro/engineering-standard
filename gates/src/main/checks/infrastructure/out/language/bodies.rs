//! Whether a test body is `expected`, `result` and one equality of both.

use super::syntax::{Source, children, last_segment, text};
use tree_sitter::Node;

const EQUALITY: &str = "assert_eq";
/// What reads only part of an outcome.
const PARTIAL: [&str; 5] = [
    "contains",
    "starts_with",
    "ends_with",
    "is_some_and",
    "is_ok_and",
];
/// Blocks, where statements would hide.
const BLOCKS: [&str; 2] = ["block", "unsafe_block"];
/// What reads the outcome of what stands first under it.
const READS: [&str; 7] = [
    "try_expression",
    "await_expression",
    "index_expression",
    "parenthesized_expression",
    "type_cast_expression",
    "reference_expression",
    "unary_expression",
];

pub(super) fn is_shaped(function: Source<'_>) -> bool {
    let Source { node, code } = function;
    let parts = node.child_by_field_name("body").map(children);
    let statements: Vec<Node<'_>> = parts
        .into_iter()
        .flatten()
        .filter(|part| part.is_named() && !part.kind().ends_with("comment"))
        .collect();
    let &[first, second, last] = statements.as_slice() else {
        return false;
    };
    let expected = bound(Source { node: first, code });
    let result = bound(Source { node: second, code });
    let named =
        expected.is_some_and(stated) && result.is_some_and(|held| called(Named { held, code }));
    named && is_equality(Source { node: last, code })
}

/// Whether it binds `expected` to a value written as one.
fn stated(held: Binding<'_>) -> bool {
    held.name == "expected" && !BLOCKS.contains(&held.value.kind())
}

struct Named<'held> {
    held: Binding<'held>,
    code: &'held str,
}

fn called(named: Named<'_>) -> bool {
    let Named { held, code } = named;
    let node = held.value;
    held.name == "result" && is_call(Source { node, code })
}

struct Binding<'held> {
    name: &'held str,
    value: Node<'held>,
}

fn bound(statement: Source<'_>) -> Option<Binding<'_>> {
    let Source { node, code } = statement;
    let pattern = node.child_by_field_name("pattern")?;
    let value = node.child_by_field_name("value")?;
    let name = text(Source {
        node: pattern,
        code,
    });
    let bare =
        node.kind() == "let_declaration" && node.child_by_field_name("alternative").is_none();
    bare.then_some(Binding { name, value })
}

/// Whether the value is one call, followed only by what reads it.
fn is_call(value: Source<'_>) -> bool {
    let Source { mut node, code } = value;
    while let Some(read) = read(node) {
        if is_partial(Source { node, code }) {
            return false;
        }
        node = read;
    }
    match node.kind() {
        "call_expression" => !is_of_closure(node),
        "struct_expression" => true,
        "identifier" | "scoped_identifier" => is_type(text(Source { node, code })),
        _ => false,
    }
}

fn is_partial(read: Source<'_>) -> bool {
    let Source { node, code } = read;
    let called = node.child_by_field_name("function");
    let method = called.and_then(|called| called.child_by_field_name("field"));
    method.is_some_and(|node| PARTIAL.contains(&text(Source { node, code })))
}

fn is_of_closure(call: Node<'_>) -> bool {
    let called = call.child_by_field_name("function");
    let held = called.filter(|node| node.kind() == "parenthesized_expression");
    let inner = held.and_then(|node| node.named_child(0));
    inner.is_some_and(|node| node.kind() == "closure_expression")
}

/// What the node reads, when all it does is read.
fn read(node: Node<'_>) -> Option<Node<'_>> {
    match node.kind() {
        "field_expression" => node.child_by_field_name("value"),
        "call_expression" => receiver(node),
        kind if READS.contains(&kind) => {
            let parts = children(node).into_iter();
            parts
                .filter(|part| part.is_named())
                .find(|part| part.kind() != "mutable_specifier")
        }
        _ => None,
    }
}

/// What a method call is made on.
fn receiver(call: Node<'_>) -> Option<Node<'_>> {
    let mut called = call.child_by_field_name("function")?;
    if called.kind() == "generic_function" {
        called = called.child_by_field_name("function")?;
    }
    let method = called.kind() == "field_expression";
    method
        .then_some(called)
        .and_then(|node| node.child_by_field_name("value"))
}

/// A capitalised name with a small letter: a unit struct, not a constant.
fn is_type(path: &str) -> bool {
    let name = last_segment(path);
    let capital = name.starts_with(|letter: char| letter.is_uppercase());
    capital && name.contains(|letter: char| letter.is_lowercase())
}

fn is_equality(statement: Source<'_>) -> bool {
    let Source { mut node, code } = statement;
    if node.kind() == "expression_statement" {
        node = node.named_child(0).unwrap_or(node);
    }
    let name = node.child_by_field_name("macro");
    let equality = name.is_some_and(|node| last_segment(text(Source { node, code })) == EQUALITY);
    let written = text(Source { node, code }).split_once('!');
    let inner = written.map_or("", |parts| parts.1.trim());
    let inner = inner
        .get(1..inner.len().saturating_sub(1))
        .unwrap_or_default();
    let mut operands: Vec<&str> = inner.split(',').map(str::trim).collect();
    operands.retain(|operand| !operand.is_empty());
    operands.sort_unstable();
    equality && operands == ["expected", "result"]
}
