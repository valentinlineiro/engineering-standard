//! The file `agents` as written: one JSON object with its environments.

use super::super::declaration::{Allowed, repeats_a_key, strangers};
use super::models::{self, Model};
use super::source::Source;
use crate::checks::domain::agents::{Form, Named};
use crate::checks::domain::shared::{ReadError, unreadable};
use serde_json::Value;

pub(super) const LIST: &str = "agents";
const FILE: [&str; 1] = ["environments"];
const ENVIRONMENT: [&str; 11] = [
    "name", "harness", "models", "tools", "skills", "plugins", "servers", "network", "secrets",
    "stop", "defined",
];
const HARNESS: [&str; 2] = ["name", "version"];
/// The harness an adapter reads.
const READ: &str = "claude-code";
/// The lists of what an environment loads, unless the tree holds it.
const LOADED: [(&str, Form); 3] = [
    ("plugins", Form::Commit),
    ("skills", Form::Commit),
    ("servers", Form::Package),
];
/// What an environment the tree defines also states.
const ENFORCED: [&str; 6] = [
    "tools", "skills", "plugins", "servers", "network", "secrets",
];

/// The tree paths that configure any environment of the file.
pub fn defined(text: &str) -> Result<Vec<String>, ReadError> {
    let file = object(text)?;
    let mut paths = Vec::new();
    for environment in environments(&file)? {
        if let Some(fault) = faults(environment).into_iter().next() {
            return Err(refused(&fault));
        }
        let items = environment["defined"].as_array().into_iter().flatten();
        paths.extend(items.filter_map(Value::as_str).map(str::to_string));
    }
    Ok(paths)
}

/// What the file names for its environments to run.
pub fn named(source: Source<'_>) -> Result<Vec<Named>, ReadError> {
    defined(source.text)?;
    let file = object(source.text)?;
    let mut named = Vec::new();
    for environment in environments(&file)? {
        let source = &source;
        named.extend(read(Listed {
            environment,
            source,
        })?);
    }
    Ok(named)
}

fn read(listed: Listed<'_>) -> Result<Vec<Named>, ReadError> {
    let harness = listed.environment["harness"]["name"].as_str();
    let harness = harness.unwrap_or_default();
    if harness != READ {
        return Err(refused(&format!("no adapter reads the harness {harness}")));
    }
    Ok(built_from(listed))
}

struct Listed<'held> {
    environment: &'held Value,
    source: &'held Source<'held>,
}

fn built_from(listed: Listed<'_>) -> Vec<Named> {
    let path = listed.source.path;
    let models = texts(Field {
        environment: listed.environment,
        name: "models",
    });
    let models = models.map(|id| models::named(Model { path, id }));
    let others = versions(listed).map(|(identifier, form)| Named {
        path: path.to_string(),
        identifier: identifier.to_string(),
        form,
    });
    others.chain(models).collect()
}

/// The harness and what it loads, each with what would fix it.
fn versions<'held>(listed: Listed<'held>) -> impl Iterator<Item = (&'held str, Form)> {
    let Listed {
        environment,
        source,
    } = listed;
    let version = environment["harness"]["version"].as_str().into_iter();
    let version = version.map(|version| (version, Form::Version));
    let loaded = LOADED.iter().flat_map(move |loaded| {
        let name = loaded.0;
        let items = texts(Field { environment, name });
        let items = items.filter(|item| !is_committed(Item { item, source }));
        items.map(|item| (item, loaded.1))
    });
    version.chain(loaded)
}

struct Item<'held> {
    item: &'held str,
    source: &'held Source<'held>,
}

/// A path written as one, `./`, that the commit holds: else a package or
/// plugin of the same name would pass for it.
fn is_committed(asked: Item<'_>) -> bool {
    let path = asked.item.strip_prefix("./");
    path.is_some_and(|path| asked.source.holds(path))
}

struct Field<'held> {
    environment: &'held Value,
    name: &'static str,
}

fn texts<'held>(field: Field<'held>) -> impl Iterator<Item = &'held str> {
    let items = field.environment[field.name].as_array().into_iter();
    items.flatten().filter_map(Value::as_str)
}

fn refused(fault: &str) -> ReadError {
    unreadable(format!("{}: {fault}", LIST))
}

fn object(text: &str) -> Result<Value, ReadError> {
    let file: Value = serde_json::from_str(text).unwrap_or_default();
    if !file.is_object() {
        return Err(refused("not a JSON object"));
    }
    if repeats_a_key(text) {
        return Err(refused("a key is repeated"));
    }
    Ok(file)
}

fn environments(file: &Value) -> Result<&Vec<Value>, ReadError> {
    let names = &FILE;
    if let Some(fault) = strangers(Allowed { value: file, names }).next() {
        return Err(refused(&fault));
    }
    let listed = file["environments"].as_array();
    let listed = listed.filter(|environments| !environments.is_empty());
    listed.ok_or_else(|| refused("names no environment"))
}

fn faults(environment: &Value) -> Vec<String> {
    let top = strangers(Allowed {
        value: environment,
        names: &ENVIRONMENT,
    });
    let harness = strangers(Allowed {
        value: &environment["harness"],
        names: &HARNESS,
    });
    let name = environment["name"].as_str().unwrap_or("an environment");
    let lacking = lacking(environment).into_iter();
    let lacking = lacking.map(|field| format!("{name}: no {field}"));
    top.chain(harness).chain(lacking).collect()
}

/// The fields that are missing or do not hold what their name says.
fn lacking(environment: &Value) -> Vec<&'static str> {
    let harness = &environment["harness"];
    let mut held = vec![
        ("name", environment["name"].is_string()),
        (
            "harness",
            HARNESS.iter().all(|key| harness[*key].is_string()),
        ),
        ("models", is_list(&environment["models"])),
        ("defined", is_list(&environment["defined"])),
    ];
    if is_in_the_tree(environment) {
        held.extend(ENFORCED.map(|field| (field, is_list(&environment[field]))));
        held.push(("stop", environment["stop"].is_string()));
    }
    let missing = held.into_iter().filter(|field| !field.1);
    missing.map(|field| field.0).collect()
}

fn is_in_the_tree(environment: &Value) -> bool {
    let paths = environment["defined"].as_array();
    paths.is_some_and(|paths| !paths.is_empty())
}

fn is_list(value: &Value) -> bool {
    let items = value.as_array();
    items.is_some_and(|items| items.iter().all(Value::is_string))
}
