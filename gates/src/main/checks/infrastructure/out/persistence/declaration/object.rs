use super::keys::repeats_a_key;
use serde_json::Value;

/// The object a JSON text writes, or why it writes none.
pub(in super::super) fn object(text: &str) -> Result<Value, String> {
    match serde_json::from_str::<Value>(text) {
        Ok(file) if file.is_object() => Ok(file),
        Ok(_) => Err("not a JSON object".to_string()),
        Err(fault) => Err(format!("not a JSON object: {fault}")),
    }
}

/// An object that names each of its keys once.
pub(in super::super) fn record(text: &str) -> Result<Value, String> {
    let record = object(text)?;
    unrepeated(text)?;
    Ok(record)
}

fn unrepeated(text: &str) -> Result<(), String> {
    match repeats_a_key(text) {
        Ok(false) => Ok(()),
        Ok(true) => Err("a key is repeated".to_string()),
        Err(fault) => Err(format!("a key cannot be read: {fault}")),
    }
}
