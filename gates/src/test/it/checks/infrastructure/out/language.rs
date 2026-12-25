use crate::scratch::empty;
use gate::checks::application::language::Language;
use gate::checks::domain::product::{Facts, Source, Unit};
use gate::checks::infrastructure::out::language::Rust;
use std::fs;

fn unit(text: &str) -> Unit {
    Unit {
        path: "p/src/a.rs".to_string(),
        root: "p/".to_string(),
        source: Source {
            text: text.to_string(),
            edition: Some("2024".to_string()),
        },
        facts: Facts::default(),
    }
}

fn unformatted(found: (&str, &str)) -> Option<Vec<String>> {
    let formatter = Rust::new(empty(found.0));
    formatter.unformatted(&[unit(found.1)]).ok()
}

#[test]
fn shouldNameTheUnitWhenRustfmtWouldChangeIt() {
    let expected = Some(vec!["p/src/a.rs".to_string()]);
    let result = unformatted(("changed", "fn  a(){}\n"));
    assert_eq!(result, expected);
}

#[test]
fn shouldNameNothingWhenTheUnitIsFormatted() {
    let expected = Some(Vec::new());
    let result = unformatted(("formatted", "mod gone;\n\nfn a() {}\n"));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenTheUnitDoesNotParse() {
    let expected = None;
    let result = unformatted(("unparsed", "fn {\n"));
    assert_eq!(result, expected);
}

#[test]
fn shouldNameTheUnitWhenAConfigBesideItSilencesTheFormatter() {
    let expected = Some(vec!["p/src/a.rs".to_string()]);
    let root = empty("silenced");
    fs::create_dir(root.join("p")).expect("folder");
    let config = root.join("p/rustfmt.toml");
    fs::write(config, "disable_all_formatting = true\n").expect("config");
    let result = Rust::new(root).unformatted(&[unit("fn  a(){}\n")]).ok();
    assert_eq!(result, expected);
}
