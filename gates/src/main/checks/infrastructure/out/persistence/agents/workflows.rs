//! What a workflow that runs Claude Code names for it to run.

use super::models::{self, is_model_setting};
use super::recognition::{is_harness_step, uses};
use super::source::{Claim, Source};
use super::yaml::{documents, mappings};
use crate::checks::domain::agents::{Form, Named};
use yaml_rust2::Yaml;

/// The inputs and flags that load what the adapter cannot read.
const UNREAD: &str = include_str!("../../../../../../../../adapters/claude-code/unread-inputs");
const MODEL_FLAGS: [&str; 2] = ["--model", "--fallback-model"];
/// The input without which the action installs the latest harness.
const HARNESS: &str = "path_to_claude_code_executable";
const EXPRESSION: &str = "${{";
/// The only expression no one who writes a request can set.
const RUNNER_TEMP: [&str; 2] = ["${{ runner.temp }}", "${{runner.temp}}"];

pub fn named(source: Source<'_>) -> Vec<Named> {
    match documents(source.text) {
        Ok(documents) => source.claimed(judged(&documents)),
        Err(fault) => {
            let what = format!("a file that is not YAML: {fault}");
            let unread = uses(source.text).then(|| Claim::loose(&what));
            source.claimed(unread.into_iter().collect())
        }
    }
}

fn judged(documents: &[Yaml]) -> Vec<Claim> {
    let nodes = mappings(documents);
    let steps = nodes.iter().copied().filter(|node| is_harness_step(node));
    let mut claims: Vec<Claim> = steps.flat_map(step).collect();
    if !claims.is_empty() {
        claims.extend(nodes.iter().copied().flat_map(declared));
    }
    claims
}

/// The action of a step and what its inputs give the harness.
fn step(node: &Yaml) -> Vec<Claim> {
    let inputs = &node["with"];
    let used = node["uses"].as_str().unwrap_or_default();
    let mut claims = vec![Claim {
        identifier: used.to_string(),
        form: Form::Commit,
    }];
    claims.extend(flagged(inputs));
    claims.extend(missing(inputs));
    claims.extend(unread(inputs));
    claims
}

/// The value of an input, its name taken in any case.
fn input<'held>(asked: Input<'held>) -> Option<&'held Yaml> {
    let Input { inputs, name } = asked;
    let mut entries = inputs.as_hash().into_iter().flatten();
    let found = entries.find(|(key, _)| {
        let key = key.as_str().unwrap_or_default();
        key.eq_ignore_ascii_case(name)
    });
    found.map(|entry| entry.1)
}

struct Input<'held> {
    inputs: &'held Yaml,
    name: &'held str,
}

fn text<'held>(asked: Input<'held>) -> &'held str {
    input(asked).and_then(Yaml::as_str).unwrap_or_default()
}

fn arguments(inputs: &Yaml) -> &str {
    let name = "claude_args";
    text(Input { inputs, name })
}

/// The arguments as a shell takes them: a quoted space does not part them.
fn words(inputs: &Yaml) -> impl Iterator<Item = String> {
    let mut quote = None;
    let parts = arguments(inputs).split(move |letter: char| {
        match letter {
            '"' | '\'' if quote.is_none() => quote = Some(letter),
            _ if quote == Some(letter) => quote = None,
            _ => {}
        }
        quote.is_none() && letter.is_whitespace()
    });
    let words = parts.map(|word| word.replace(['"', '\''], ""));
    words.filter(|word| !word.is_empty())
}

/// The models the flags name and the flags that load what cannot be read.
fn flagged(inputs: &Yaml) -> Vec<Claim> {
    let mut words = words(inputs);
    let mut claims = Vec::new();
    while let Some(word) = words.next() {
        let (flag, attached) = match word.split_once('=') {
            Some((flag, value)) => (flag, Some(value.to_string())),
            None => (word.as_str(), None),
        };
        if UNREAD.lines().any(|unread| unread == flag) {
            claims.push(Claim::loose(flag));
        }
        if MODEL_FLAGS.contains(&flag) {
            let value = attached.or_else(|| words.next()).unwrap_or_default();
            claims.extend(value.split(',').map(models::claim));
        }
    }
    claims
}

/// What a step has to state so that nothing is chosen for it.
fn missing(inputs: &Yaml) -> Vec<Claim> {
    let chosen = words(inputs).any(|word| word.split('=').next() == Some(MODEL_FLAGS[0]));
    let name = HARNESS;
    let installed = !text(Input { inputs, name }).is_empty();
    let model = (!chosen).then_some("a step with no --model");
    let harness = (!installed).then_some("a step with no path_to_claude_code_executable");
    model.into_iter().chain(harness).map(Claim::loose).collect()
}

/// The inputs, and the arguments, that hold what cannot be read.
fn unread(inputs: &Yaml) -> Vec<Claim> {
    let names = UNREAD.lines().filter_map(|line| line.strip_suffix(':'));
    let set = names.filter(|name| is_set(Input { inputs, name }));
    let hidden = is_hidden(arguments(inputs)).then_some("claude_args that cannot be read");
    set.chain(hidden).map(Claim::loose).collect()
}

fn is_set(asked: Input<'_>) -> bool {
    let value = input(asked);
    value.is_some_and(|value| !value.is_null() && value.as_str() != Some(""))
}

/// Whether an expression, a variable, an escape or a comment is in the way.
fn is_hidden(arguments: &str) -> bool {
    let known = RUNNER_TEMP
        .iter()
        .fold(arguments.to_string(), |rest, known| rest.replace(known, ""));
    let is_commented = known.split_whitespace().any(|word| word.starts_with('#'));
    is_commented || known.contains(['$', '\\'])
}

/// What a mapping anywhere in the workflow sets for the run.
fn declared(node: &Yaml) -> Vec<Claim> {
    let entries = node.as_hash().into_iter().flatten();
    let entries = entries.filter_map(|(key, value)| {
        let key = key.as_str()?;
        set_by(Entry { key, value })
    });
    entries.collect()
}

struct Entry<'held> {
    key: &'held str,
    value: &'held Yaml,
}

fn set_by(entry: Entry<'_>) -> Option<Claim> {
    let Entry { key, value } = entry;
    if is_model_setting(key) {
        let written = value.as_str().map(str::to_string);
        return Some(models::claim(
            &written.unwrap_or_else(|| format!("{value:?}")),
        ));
    }
    let text = value.as_str().unwrap_or_default();
    let is_hidden = key == "env" && text.contains(EXPRESSION);
    let writes = text.contains("GITHUB_ENV") && text.contains("_MODEL");
    let is_hidden = is_hidden || key == "run" && writes;
    is_hidden.then(|| Claim::loose(text))
}
