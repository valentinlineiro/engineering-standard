//! What the committed settings of Claude Code name for it to run.

use super::models::{self, is_model_setting};
use super::source::{Claim, Source};
use crate::checks::domain::agents::{Form, Named};
use serde_json::{Map, Value};

/// The keys that choose a model, at any depth: hooks choose one too.
const MODEL_KEYS: [&str; 2] = ["model", "advisorModel"];
/// The kinds of marketplace that are held at a `ref`.
const HELD_AT_A_REF: [&str; 2] = ["github", "git"];

pub fn named(source: Source<'_>) -> Vec<Named> {
    let file: Value = serde_json::from_str(source.text).unwrap_or_default();
    if !file.is_object() {
        return source.claimed(vec![unreadable_file()]);
    }
    let models = chosen(&file).into_iter().map(|id| models::claim(&id));
    let plugins = entries(&file["enabledPlugins"]);
    let plugins = plugins.filter(|entry| entry.1 != &Value::Bool(false));
    let plugins = plugins.map(|(name, _)| plugin(Plugin { file: &file, name }));
    let overrides = entries(&file["modelOverrides"]).next();
    let overrides = overrides.map(|_| Claim::loose("modelOverrides"));
    source.claimed(models.chain(plugins).chain(overrides).collect())
}

/// A file that names what cannot be seen: fail closed.
pub(super) fn unreadable_file() -> Claim {
    Claim::loose("a file whose names cannot be read")
}

fn entries(value: &Value) -> impl Iterator<Item = (&String, &Value)> {
    value.as_object().into_iter().flat_map(Map::iter)
}

fn chosen(file: &Value) -> Vec<String> {
    let fallback = &file["fallbackModel"];
    let fallbacks = fallback.as_array().into_iter().flatten();
    let single = Some(fallback).filter(|value| !value.is_null() && !value.is_array());
    let variables = entries(&file["env"]).filter(|entry| is_model_setting(entry.0));
    let values = keyed(file).into_iter().chain(single).chain(fallbacks);
    let values = values.chain(variables.map(|entry| entry.1));
    values.map(text).collect()
}

/// The value of every key that chooses a model, however deep.
fn keyed(file: &Value) -> Vec<&Value> {
    let mut pending = vec![file];
    let mut found = Vec::new();
    while let Some(node) = pending.pop() {
        pending.extend(node.as_array().into_iter().flatten());
        pending.extend(entries(node).map(|entry| entry.1));
        let keys = entries(node).filter(|entry| MODEL_KEYS.contains(&entry.0.as_str()));
        found.extend(keys.map(|entry| entry.1));
    }
    found
}

fn text(value: &Value) -> String {
    let written = value.as_str().map(str::to_string);
    written.unwrap_or_else(|| value.to_string())
}

struct Plugin<'held> {
    file: &'held Value,
    name: &'held str,
}

/// An enabled plugin with the commit its marketplace is held at. Its name
/// alone never fixes it, whatever it spells.
fn plugin(asked: Plugin<'_>) -> Claim {
    let Plugin { file, name } = asked;
    let market = name.rsplit_once('@').map(|parts| parts.1);
    let source = &file["extraKnownMarketplaces"][market.unwrap_or_default()]["source"];
    let kind = source["source"].as_str().unwrap_or_default();
    let held = source["ref"].as_str();
    let held = held.filter(|_| HELD_AT_A_REF.contains(&kind));
    held.map_or_else(
        || Claim::loose(name),
        |commit| Claim {
            identifier: format!("{name}@{commit}"),
            form: Form::Commit,
        },
    )
}
