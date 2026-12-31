//! A YAML file as its parser reads it, however its values are written.

use yaml_rust2::{Yaml, YamlLoader};

/// The tags that, on a key they do not fit, make the parser read every entry
/// after it shifted by one, with nothing left in the result to show it.
const SHIFTING: [&str; 5] = ["!!null", "!!int", "!!float", "!!bool", "tag:yaml.org"];

fn loaded(text: &str) -> Result<Vec<Yaml>, String> {
    YamlLoader::load_from_str(text).map_err(|fault| fault.to_string())
}

/// An error when the file is not YAML, or would be read wrong: a shifting tag, or a
/// merge key, which the parser does not apply.
// ponytail: aliases are expanded in memory and depth is not bounded; a file
// built to blow up stops the gate, which fails closed.
pub(super) fn documents(text: &str) -> Result<Vec<Yaml>, String> {
    let documents = loaded(text)?;
    let is_shifted = SHIFTING.iter().any(|tag| text.contains(tag));
    let is_misread = is_shifted || mappings(&documents).into_iter().any(holds_a_merge_key);
    if is_misread {
        return Err("a tag or a merge key the parser misreads".to_string());
    }
    Ok(documents)
}

fn holds_a_merge_key(node: &Yaml) -> bool {
    let mut keys = node
        .as_hash()
        .into_iter()
        .flat_map(|entries| entries.keys());
    keys.any(|key| key.as_str() == Some("<<"))
}

/// Every mapping of the documents, at any depth.
pub(super) fn mappings(documents: &[Yaml]) -> Vec<&Yaml> {
    let mut pending: Vec<&Yaml> = documents.iter().collect();
    let mut found = Vec::new();
    while let Some(node) = pending.pop() {
        pending.extend(node.as_vec().into_iter().flatten());
        let entries = node.as_hash().into_iter().flatten();
        pending.extend(entries.map(|entry| entry.1));
        found.extend(node.as_hash().map(|_| node));
    }
    found
}
