//! The branches on a variant or a type, and the variants declared.

use super::branching::Found;
use super::owners::{Owners, bare};
use super::syntax::{Source, children, descendants, last_segment, text};
use super::type_tests::is_type_test;
use super::variants::named;
use crate::checks::domain::product::{Branch, On};
use tree_sitter::Node;

const COMPARISONS: [&str; 2] = ["==", "!="];
const MATCHES: &str = "matches";
const GUARD: &str = "if";
const OWN: &str = "Self";
const CONSTRUCTOR: &str = "new";
/// What a compared variant may stand in.
const WRAPPERS: [&str; 9] = [
    "reference_expression",
    "parenthesized_expression",
    "tuple_expression",
    "array_expression",
    "unary_expression",
    "type_cast_expression",
    "arguments",
    "field_initializer_list",
    "field_initializer",
];

pub(super) struct Sought<'held> {
    pub found: Found<'held>,
    pub owners: &'held Owners,
}

pub(super) fn branches(sought: Sought<'_>) -> Option<Branch> {
    let found = sought.found;
    let line = found.line();
    if is_type_test(found) {
        return Some(Branch { line, on: On::Type });
    }
    let code = found.source().code;
    let looked = looked(found).into_iter();
    let named: Vec<String> = looked
        .flat_map(|node| named(Source { node, code }))
        .collect();
    if named.is_empty() {
        return None;
    }
    let owner = sought.owners.around(found);
    outside(Named { named, owner }).map(|on| Branch { line, on })
}

struct Named<'held> {
    named: Vec<String>,
    owner: Option<&'held str>,
}

/// The variants named outside the methods of their enumeration.
fn outside(asked: Named<'_>) -> Option<On> {
    let Named { named, owner } = asked;
    let named = named.into_iter();
    let outside = named.filter(|variant| !is_of(Owned { variant, owner }));
    let outside: Vec<String> = outside.collect();
    (!outside.is_empty()).then_some(On::Variants(outside))
}

/// The parts of a branch that name what it looks for, their guards aside.
fn looked(found: Found<'_>) -> Vec<Node<'_>> {
    let node = found.node;
    let pattern = node.child_by_field_name("pattern").into_iter();
    match node.kind() {
        "match_arm" => pattern.flat_map(unguarded).collect(),
        "let_condition" => pattern.collect(),
        "let_declaration" if node.child_by_field_name("alternative").is_some() => pattern.collect(),
        "binary_expression" => compared(found),
        "macro_invocation" => matched(found),
        _ => Vec::new(),
    }
}

fn unguarded(pattern: Node<'_>) -> Vec<Node<'_>> {
    let parts = children(pattern).into_iter();
    parts.take_while(|part| part.kind() != GUARD).collect()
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
            "struct_expression" => {
                paths.extend(node.child_by_field_name("name"));
                pending.extend(node.child_by_field_name("body"));
            }
            "call_expression" => pending.extend(constructed(Source { node, ..operand })),
            kind if WRAPPERS.contains(&kind) => pending.extend(children(node)),
            _ => {}
        }
    }
    paths
}

/// A variant built with its values, or what a constructor holds.
fn constructed(call: Source<'_>) -> Vec<Node<'_>> {
    let function = call.node.child_by_field_name("function");
    let holds = function.is_some_and(|node| constructs(text(Source { node, ..call })));
    let arguments = call.node.child_by_field_name("arguments");
    let held = arguments.filter(|_| holds);
    function.into_iter().chain(held).collect()
}

/// `Some`, `Ok`, a tuple struct or `new`.
fn constructs(called: &str) -> bool {
    let name = bare(called);
    name == CONSTRUCTOR || name.starts_with(char::is_uppercase)
}

/// The path ends in `matches!`, after its first comma and before its guard.
fn matched(found: Found<'_>) -> Vec<Node<'_>> {
    let node = found.node;
    let code = found.source().code;
    let name = node.child_by_field_name("macro");
    let name = name.map(|node| last_segment(text(Source { node, code })));
    let body = children(node).into_iter().last();
    let body = body.filter(|_| name == Some(MATCHES));
    let parts = body.map(children).unwrap_or_default().into_iter();
    let pattern = parts.skip_while(|part| part.kind() != ",");
    let pattern = pattern.take_while(|part| part.kind() != GUARD);
    let held = pattern.flat_map(descendants);
    held.filter(|node| node.kind() == "::").collect()
}

struct Owned<'held> {
    variant: &'held str,
    owner: Option<&'held str>,
}

fn is_of(owned: Owned<'_>) -> bool {
    let holder = owned.variant.split("::").next();
    holder == Some(OWN) || holder == owned.owner
}
