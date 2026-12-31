//! Where a `match`, an `if let` or a `let else` takes the failure.

use super::outcomes::{Arm, outcomes};
use super::syntax::{Source, children, descendants, text};
use tree_sitter::Node;

const ERR: &str = "Err";
const OK: &str = "Ok";
const ANY: &str = "_";
const NAME: &str = "identifier";
/// What a total pattern holds inside its variant.
const EVERY: [&str; 2] = [NAME, "remaining_field_pattern"];

/// The arms of a node that take a failure.
pub(super) fn arms(node: Source<'_>) -> Vec<Arm<'_>> {
    match node.node.kind() {
        "match_expression" => matched(node),
        "if_expression" => branched(node),
        "let_declaration" => bound(node),
        _ => Vec::new(),
    }
}

/// The `Err` arms of a `match`, and what catches the errors they leave.
fn matched(said: Source<'_>) -> Vec<Arm<'_>> {
    let block = said.node.child_by_field_name("body");
    let inside = block.map(children).unwrap_or_default().into_iter();
    let arms = inside.filter(|node| node.kind() == "match_arm");
    let arms: Vec<Source<'_>> = arms.map(|node| Source { node, ..said }).collect();
    let left = arms.iter().any(|arm| !taken(*arm).is_empty());
    let left = left && !arms.iter().any(|arm| takes_every(*arm));
    let failing = arms.into_iter().filter(|arm| {
        let caught = left && pattern(*arm).is_some_and(catches_all);
        caught || taken(*arm).contains(&ERR)
    });
    failing.filter_map(of_match).collect()
}

fn pattern(arm: Source<'_>) -> Option<Source<'_>> {
    let held = arm.node.child_by_field_name("pattern")?;
    held.child(0).map(|node| Source { node, ..arm })
}

fn taken(arm: Source<'_>) -> Vec<&str> {
    pattern(arm).map(outcomes).unwrap_or_default()
}

/// Whether the arm takes every error: an `Err` of anything, unguarded.
fn takes_every(arm: Source<'_>) -> bool {
    let held = arm.node.child_by_field_name("pattern");
    let guarded = held.is_some_and(|held| held.child_by_field_name("condition").is_some());
    let failing = pattern(arm).filter(|_| !guarded && taken(arm) == [ERR]);
    failing.is_some_and(|pattern| {
        let mut cursor = pattern.node.walk();
        let inside = pattern.node.named_children(&mut cursor);
        let mut inside = inside.skip(1);
        inside.all(|node| EVERY.contains(&node.kind()) && is_binding(Source { node, ..pattern }))
    })
}

/// `_`, or a name: a capital starts a constant or a variant.
fn catches_all(pattern: Source<'_>) -> bool {
    let named = pattern.node.kind() == NAME && is_binding(pattern);
    named || text(pattern) == ANY
}

fn is_binding(name: Source<'_>) -> bool {
    !text(name).starts_with(char::is_uppercase)
}

fn of_match(arm: Source<'_>) -> Option<Arm<'_>> {
    let held = arm.node.child_by_field_name("pattern")?;
    let at = held.child(0)?;
    let value = arm.node.child_by_field_name("value");
    let guard = held.child_by_field_name("condition");
    Some(Arm {
        at,
        bound: Some(Source { node: at, ..arm }),
        guard: guard
            .map(|node| Source { node, ..arm })
            .into_iter()
            .collect(),
        body: value.map(|node| Source { node, ..arm }),
    })
}

/// One `let` of the condition of an `if`.
#[derive(Clone, Copy)]
struct Test<'held> {
    branch: Source<'held>,
    test: Node<'held>,
}

fn branched(said: Source<'_>) -> Vec<Arm<'_>> {
    let Some(condition) = said.node.child_by_field_name("condition") else {
        return Vec::new();
    };
    let chained = condition.kind() == "let_chain";
    let tests = if chained {
        children(condition)
    } else {
        vec![condition]
    };
    let tests = tests.into_iter();
    let tests = tests.filter(|node| node.kind() == "let_condition");
    let found = tests.filter_map(|test| branch(Test { branch: said, test }));
    found.collect()
}

/// The branch an `if let` gives the failure: the first for `Err`, `else` for `Ok`.
fn branch(asked: Test<'_>) -> Option<Arm<'_>> {
    let Test { branch, test } = asked;
    let at = test.child_by_field_name("pattern")?;
    let source = Source { node: at, ..branch };
    let taken = outcomes(source);
    let failed = taken.contains(&ERR);
    let body = if failed {
        branch.node.child_by_field_name("consequence")
    } else {
        otherwise(branch.node)
    };
    (failed || taken.contains(&OK)).then_some(Arm {
        at,
        bound: failed.then_some(source),
        guard: beside(asked),
        body: body.map(|node| Source { node, ..branch }),
    })
}

/// What the rest of a chain asks.
fn beside(asked: Test<'_>) -> Vec<Source<'_>> {
    let Test { branch, test } = asked;
    let chain = test.parent().filter(|node| node.kind() == "let_chain");
    let parts = chain.map(children).unwrap_or_default().into_iter();
    let others = parts.filter(|node| *node != test);
    let others = others.flat_map(descendants);
    others.map(|node| Source { node, ..branch }).collect()
}

fn otherwise(branch: Node<'_>) -> Option<Node<'_>> {
    let clause = branch.child_by_field_name("alternative")?;
    let mut cursor = clause.walk();
    let inside = clause.named_children(&mut cursor);
    inside
        .filter(|node| !node.kind().ends_with("comment"))
        .last()
}

/// The `else` of a `let Ok`.
fn bound(said: Source<'_>) -> Vec<Arm<'_>> {
    let Some(at) = said.node.child_by_field_name("pattern") else {
        return Vec::new();
    };
    let otherwise = said.node.child_by_field_name("alternative");
    let names = outcomes(Source { node: at, ..said });
    let failing = otherwise.filter(|_| names.contains(&OK));
    let arm = failing.map(|node| Arm {
        at,
        bound: None,
        guard: Vec::new(),
        body: Some(Source { node, ..said }),
    });
    arm.into_iter().collect()
}
