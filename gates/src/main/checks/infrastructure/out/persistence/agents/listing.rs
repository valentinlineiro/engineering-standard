//! The file `agents` as written: one JSON object with its environments.

use super::super::declaration::{Allowed, repeats_a_key, strangers};
use crate::checks::domain::shared::{ReadError, unreadable};
use serde_json::Value;

pub(super) const LIST: &str = "agents";
const FILE: [&str; 1] = ["environments"];
const ENVIRONMENT: [&str; 11] = [
    "name", "harness", "models", "tools", "skills", "plugins", "servers", "network", "secrets",
    "stop", "defined",
];
const HARNESS: [&str; 2] = ["name", "version"];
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
