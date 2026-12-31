use super::{Name, Package, Products, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation, written_number};
use std::collections::BTreeSet;

const BANNED: [&str; 7] = ["temp", "tmp", "obj", "thing", "stuff", "foo", "bar"];
const SUFFIXES: [&str; 3] = ["info", "data", "impl"];
const ANYWHERE: [&str; 4] = ["util", "utils", "misc", "miscellaneous"];
const AT_END: [&str; 4] = ["helper", "helpers", "common", "commons"];
const INDEXES: [&str; 3] = ["i", "j", "k"];

/// NAME-1, NAME-2 and NAME-4.
pub fn naming(products: &Products) -> Report {
    let units = products.units.iter().flat_map(judged);
    let packages = products.packages.iter().filter_map(package);
    Report {
        violations: units.chain(packages).collect(),
    }
}

fn judged(unit: &Unit) -> Vec<Violation> {
    let all = &unit.facts.declared.names;
    let names = all.iter().flat_map(|name| {
        let faults = faults(Declaration { name, all }).into_iter();
        faults.map(|(rule, fault)| {
            let path = &unit.path;
            let message = format!("line {}: `{}` {fault}", name.line, name.text);
            violation(Broken {
                rule,
                path,
                message,
            })
        })
    });
    names.chain(folders(&unit.path)).collect()
}

/// The parts of the path that are junk drawers.
fn folders(path: &str) -> impl Iterator<Item = Violation> {
    let named = path.split('/').map(stem);
    let drawers = named.filter(|name| is_drawer(name));
    drawers.map(move |name| drawer(Drawer { path, name }))
}

struct Declaration<'held> {
    name: &'held Name,
    all: &'held [Name],
}

fn faults(asked: Declaration<'_>) -> Vec<(&'static str, &'static str)> {
    let Declaration { name, all } = asked;
    let text = bare(&name.text);
    let indexes = name.role.is_index() && INDEXES.contains(&text);
    let letter = text.chars().count() == 1 && text != "_" && !indexes;
    let empty = is_empty_word(text) || is_in_series(Series { name: text, all });
    let junk = name.role.is_grouping() && is_drawer(text);
    let found = [
        letter.then_some(("NAME-1", "is a single letter")),
        empty.then_some(("NAME-2", "names nothing")),
        junk.then_some(("NAME-4", "is a junk drawer")),
    ];
    found.into_iter().flatten().collect()
}

fn package(package: &Package) -> Option<Violation> {
    let junk = is_drawer(&package.name);
    junk.then(|| {
        drawer(Drawer {
            path: &package.path,
            name: &package.name,
        })
    })
}

struct Drawer<'held> {
    path: &'held str,
    name: &'held str,
}

fn drawer(found: Drawer<'_>) -> Violation {
    let message = format!("`{}` is a junk drawer", found.name);
    violation(Broken {
        rule: "NAME-4",
        path: found.path,
        message,
    })
}

struct Broken<'held> {
    rule: &'static str,
    path: &'held str,
    message: String,
}

fn violation(found: Broken<'_>) -> Violation {
    let Broken {
        rule,
        path,
        message,
    } = found;
    Finding { path, message }.under(rule)
}

fn bare(name: &str) -> &str {
    name.strip_prefix("r#").unwrap_or(name)
}

/// A name without its extensions: from the first dot that does not lead it.
fn stem(file: &str) -> &str {
    let lead = usize::from(file.starts_with('.'));
    let end = file[lead..].find('.').map_or(file.len(), |at| at + lead);
    &file[..end]
}

fn is_empty_word(name: &str) -> bool {
    let words = words(name);
    let hidden = name.trim_start_matches('_');
    let hidden = hidden.trim_end_matches(|letter: char| letter.is_ascii_digit());
    let banned = BANNED.contains(&hidden.to_lowercase().as_str());
    let suffix = words
        .last()
        .is_some_and(|last| SUFFIXES.contains(&last.as_str()));
    banned || (words.len() > 1 && suffix)
}

struct Series<'held> {
    name: &'held str,
    all: &'held [Name],
}

/// Whether another name of the unit is one number before or after it.
fn is_in_series(asked: Series<'_>) -> bool {
    let Series { name, all } = asked;
    let Some((stem, number)) = numbered(name) else {
        return false;
    };
    let others: BTreeSet<(&str, u64)> = all
        .iter()
        .filter_map(|other| numbered(bare(&other.text)))
        .collect();
    let before = number.checked_sub(1);
    let before = before.is_some_and(|before| others.contains(&(stem, before)));
    before
        || number
            .checked_add(1)
            .is_some_and(|after| others.contains(&(stem, after)))
}

fn numbered(name: &str) -> Option<(&str, u64)> {
    let stem = name.trim_end_matches(|letter: char| letter.is_ascii_digit());
    let number = written_number(&name[stem.len()..])?;
    (!stem.is_empty()).then_some((stem, number))
}

fn is_drawer(name: &str) -> bool {
    let words = words(name);
    let last = words
        .last()
        .is_some_and(|last| AT_END.contains(&last.as_str()));
    last || words.iter().any(|word| ANYWHERE.contains(&word.as_str()))
}

/// The words of a name, lowercase: split at marks, digits and changes of case.
pub(super) fn words(name: &str) -> Vec<String> {
    let letters: Vec<char> = name.chars().collect();
    let cut = |at: usize| {
        let before = at.checked_sub(1).map(|before| letters[before]);
        let starts = before.is_some_and(char::is_lowercase);
        let ends = before.is_some_and(char::is_uppercase)
            && letters.get(at + 1).is_some_and(|next| next.is_lowercase());
        letters[at].is_uppercase() && (starts || ends)
    };
    let spaced: String = (0..letters.len())
        .flat_map(|at| [cut(at).then_some(' '), Some(letters[at])])
        .flatten()
        .collect();
    let parts = spaced.split(|letter: char| !letter.is_alphabetic());
    let parts = parts.filter(|part| !part.is_empty());
    parts.map(str::to_lowercase).collect()
}
