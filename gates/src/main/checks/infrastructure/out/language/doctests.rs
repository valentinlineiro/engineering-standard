//! The examples of the documentation that `cargo test` runs.

use super::syntax::Source;
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag};

/// The words of a fence that leave its code Rust, so it runs.
const RUNS: [&str; 6] = [
    "",
    "compile_fail",
    "no_run",
    "rust",
    "should_panic",
    "test_harness",
];
const EDITION: &str = "edition";

pub(super) fn documented(sources: &[Source<'_>]) -> bool {
    let comments = sources.iter().filter_map(|found| comment(*found));
    let mut blocks: Vec<String> = Vec::new();
    let mut next = 0;
    for (row, line) in comments {
        match blocks.last_mut() {
            Some(block) if row == next => block.push_str(&line),
            _ => blocks.push(line),
        }
        next = row + 1;
    }
    blocks.iter().any(|block| has_example(block))
}

/// The row and the Markdown of a documentation comment.
fn comment(found: Source<'_>) -> Option<(usize, String)> {
    let Source { node, code } = found;
    let written = node.utf8_text(code.as_bytes()).ok()?.trim_end();
    let line = ["///", "//!"]
        .iter()
        .find_map(|mark| written.strip_prefix(mark));
    let block = ["/**", "/*!"]
        .iter()
        .find_map(|mark| written.strip_prefix(mark));
    let text = match node.kind() {
        "line_comment" => line?.strip_prefix(' ').unwrap_or(line?).to_string(),
        "block_comment" => unstarred(block?.strip_suffix("*/")?),
        _ => return None,
    };
    Some((node.start_position().row, text + "\n"))
}

fn unstarred(body: &str) -> String {
    let lines = body.lines().map(|line| {
        let bare = line.trim_start().strip_prefix('*');
        bare.map_or(line, |rest| rest.strip_prefix(' ').unwrap_or(rest))
    });
    lines.collect::<Vec<_>>().join("\n")
}

fn has_example(markdown: &str) -> bool {
    Parser::new(markdown).any(|event| match event {
        Event::Start(Tag::CodeBlock(CodeBlockKind::Indented)) => true,
        Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
            let mut words = info.split([',', ' ']);
            words.all(|word| RUNS.contains(&word) || word.starts_with(EDITION))
        }
        _ => false,
    })
}
