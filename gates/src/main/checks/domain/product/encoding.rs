use super::{Products, Role, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

const TAGS: [&str; 10] = ["arr", "b", "bln", "dw", "lp", "lpsz", "n", "p", "str", "sz"];
const MEMBER: &str = "m_";

/// NAME-3.
pub fn encoding(products: &Products) -> Report {
    Report {
        violations: products.units.iter().flat_map(judged).collect(),
    }
}

fn judged(unit: &Unit) -> Vec<Violation> {
    let declared = &unit.facts.declared;
    let interfaces = declared.types.interfaces.iter();
    let interfaces = interfaces
        .filter(|found| is_prefixed(&found.name))
        .map(|found| (found.line, &found.name));
    let values = declared.names.iter();
    let values = values
        .filter(|name| name.role != Role::Grouping && is_tagged(&name.text))
        .map(|name| (name.line, &name.text));
    let found = interfaces.chain(values).map(|(line, name)| {
        let message = format!("line {line}: `{name}` encodes its type");
        Finding {
            path: &unit.path,
            message,
        }
        .under("NAME-3")
    });
    found.collect()
}

/// An `I` before a capitalised word.
fn is_prefixed(name: &str) -> bool {
    let mut letters = name.chars();
    let lead = letters.next() == Some('I');
    let capital = letters.next().is_some_and(char::is_uppercase);
    lead && capital && letters.next().is_some_and(char::is_lowercase)
}

/// Led by `m_`, or by a type tag and another word.
fn is_tagged(name: &str) -> bool {
    let name = name.strip_prefix("r#").unwrap_or(name);
    let name = name.trim_start_matches('_');
    let mut tags = TAGS.iter().filter_map(|tag| name.strip_prefix(tag));
    name.starts_with(MEMBER) || tags.any(starts_word)
}

fn starts_word(rest: &str) -> bool {
    match rest.strip_prefix('_') {
        Some(after) => after.starts_with(char::is_alphabetic),
        None => rest.starts_with(char::is_uppercase),
    }
}
