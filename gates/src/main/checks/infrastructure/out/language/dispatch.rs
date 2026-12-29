//! The branches on a variant or a type, and the variants declared.

use super::branching::Found;
use super::syntax::{Source, children, descendants, last_segment, text};
use crate::checks::domain::product::{Branch, On};
use tree_sitter::Node;

const TYPE_TESTS: [&str; 4] = ["type_id", "downcast", "downcast_ref", "downcast_mut"];
const COMPARISONS: [&str; 2] = ["==", "!="];
const MATCHES: &str = "matches";
const OWN: &str = "Self";
/// What a compared variant may stand in.
const WRAPPERS: [&str; 5] = [
    "reference_expression",
    "parenthesized_expression",
    "tuple_expression",
    "array_expression",
    "unary_expression",
];

pub(super) fn variants(found: Found<'_>) -> Vec<String> {
    let node = found.node;
    let body = node.child_by_field_name("body");
    let name = node.child_by_field_name("name");
    let declared = body.zip(name).filter(|_| node.kind() == "enum_item");
    let Some((body, name)) = declared else {
        return Vec::new();
    };
    let code = found.source().code;
    let name = text(Source { node: name, code });
    let variants = children(body).into_iter();
    let variants = variants.filter_map(|variant| variant.child_by_field_name("name"));
    let said = variants.map(|node| format!("{name}::{}", text(Source { node, code })));
    said.collect()
}

pub(super) fn branches(found: Found<'_>) -> Option<Branch> {
    let line = found.line();
    if is_type_test(found) {
        return Some(Branch { line, on: On::Type });
    }
    let code = found.source().code;
    let looked = looked(found).into_iter();
    let named = looked.flat_map(|node| named(Source { node, code }));
    let owner = owner(found);
    let outside = named.filter(|variant| !is_of(Owned { variant, owner }));
    let outside: Vec<String> = outside.collect();
    let on = On::Variants(outside);
    matches!(&on, On::Variants(named) if !named.is_empty()).then_some(Branch { line, on })
}

fn is_type_test(found: Found<'_>) -> bool {
    let kind = found.node.kind();
    let named = matches!(kind, "field_identifier" | "identifier") && is_tested(found);
    let any = kind == "type_identifier" && text(found.source()) == "Any";
    named || any
}

fn is_tested(found: Found<'_>) -> bool {
    TYPE_TESTS.contains(&text(found.source()))
}

/// The parts of a branch that name what it looks for.
fn looked(found: Found<'_>) -> Vec<Node<'_>> {
    let node = found.node;
    let pattern = node.child_by_field_name("pattern").into_iter();
    match node.kind() {
        "match_arm" | "let_condition" => pattern.collect(),
        "let_declaration" if node.child_by_field_name("alternative").is_some() => pattern.collect(),
        "binary_expression" => compared(found),
        "macro_invocation" => matched(found),
        _ => Vec::new(),
    }
}

/// The variants a comparison names, not what a call is given.
fn compared(found: Found<'_>) -> Vec<Node<'_>> {
    let node = found.node;
    let operator = node.child_by_field_name("operator");
    let code = found.source().code;
    let compares = operator.is_some_and(|node| COMPARISONS.contains(&text(Source { node, code })));
    let sides = ["left", "right"].into_iter();
    let sides = sides.filter_map(|side| node.child_by_field_name(side));
    let held = sides.filter(|_| compares);
    held.flat_map(|node| unwrapped(Source { node, code }))
        .collect()
}

/// The paths of an operand, through references and the constructors around it.
fn unwrapped(operand: Source<'_>) -> Vec<Node<'_>> {
    let mut pending = vec![operand.node];
    let mut paths = Vec::new();
    while let Some(node) = pending.pop() {
        match node.kind() {
            "scoped_identifier" => paths.push(node),
            "call_expression" => pending.extend(constructed(Source { node, ..operand })),
            "arguments" => pending.extend(children(node)),
            kind if WRAPPERS.contains(&kind) => pending.extend(children(node)),
            _ => {}
        }
    }
    paths
}

/// A variant built with its values, or what `Some` holds.
fn constructed(call: Source<'_>) -> Vec<Node<'_>> {
    let function = call.node.child_by_field_name("function");
    let holds = function.is_some_and(|node| text(Source { node, ..call }) == "Some");
    let arguments = call.node.child_by_field_name("arguments");
    let held = arguments.filter(|_| holds);
    function.into_iter().chain(held).collect()
}

/// The path ends in `matches!`, after its first comma.
fn matched(found: Found<'_>) -> Vec<Node<'_>> {
    let node = found.node;
    let code = found.source().code;
    let name = node.child_by_field_name("macro");
    let name = name.map(|node| last_segment(text(Source { node, code })));
    let body = children(node).into_iter().last();
    let body = body.filter(|_| name == Some(MATCHES));
    let parts = body.map(children).unwrap_or_default().into_iter();
    let pattern = parts.skip_while(|part| part.kind() != ",");
    let held = pattern.flat_map(descendants);
    held.filter(|node| node.kind() == "::").collect()
}

/// The variants each part names, `Kind::One`.
fn named(part: Source<'_>) -> Vec<String> {
    let nodes = descendants(part.node).into_iter();
    let paths = nodes.filter_map(|node| path(Source { node, ..part }));
    paths.collect()
}

fn path(said: Source<'_>) -> Option<String> {
    let node = said.node;
    let (before, after) = match node.kind() {
        "scoped_identifier" | "scoped_type_identifier" => (
            node.child_by_field_name("path")?,
            node.child_by_field_name("name")?,
        ),
        "::" => (node.prev_sibling()?, node.next_sibling()?),
        _ => return None,
    };
    let owner = last_segment(text(Source {
        node: before,
        ..said
    }));
    let variant = text(Source {
        node: after,
        ..said
    });
    Some(format!("{owner}::{variant}"))
}

/// The type whose implementation holds the node.
fn owner(found: Found<'_>) -> Option<&str> {
    let mut above = std::iter::successors(found.node.parent(), Node::parent);
    let block = above.find(|node| node.kind() == "impl_item")?;
    let node = block.child_by_field_name("type")?;
    let written = text(Source {
        node,
        code: found.source().code,
    });
    let bare = written.split('<').next().unwrap_or_default();
    Some(last_segment(bare))
}

struct Owned<'held> {
    variant: &'held str,
    owner: Option<&'held str>,
}

fn is_of(owned: Owned<'_>) -> bool {
    let holder = owned.variant.split("::").next();
    holder == Some(OWN) || holder == owned.owner
}
