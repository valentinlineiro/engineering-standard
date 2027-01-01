use crate::scratch::empty;
use gate::checks::application::formatter::Formatter;
use gate::checks::domain::product::{Facts, Source, Unit};
use gate::checks::domain::shared::ReadError;
use gate::checks::infrastructure::out::formatter::Rustfmt;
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

struct Sample<'held> {
    root: &'held str,
    text: &'held str,
}

/// The units, or the unit a failure names.
fn named(outcome: Result<Vec<String>, ReadError>) -> Result<Vec<String>, String> {
    outcome.map_err(|error| {
        let unit = error.message.split(':').next();
        unit.unwrap_or_default().to_string()
    })
}

fn unformatted(found: Sample<'_>) -> Result<Vec<String>, String> {
    let Sample { root, text } = found;
    let formatter = Rustfmt::new(empty(root));
    named(formatter.unformatted(&[unit(text)]))
}

#[test]
fn shouldNameTheUnitWhenRustfmtWouldChangeIt() {
    let expected = Ok(vec!["p/src/a.rs".to_string()]);
    let result = unformatted(Sample {
        root: "changed",
        text: "fn  a(){}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNameNothingWhenTheUnitIsFormatted() {
    let expected = Ok(Vec::new());
    let result = unformatted(Sample {
        root: "formatted",
        text: "mod gone;\n\nfn a() {}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenTheUnitDoesNotParse() {
    let expected = Err("p/src/a.rs".to_string());
    let result = unformatted(Sample {
        root: "unparsed",
        text: "fn {\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNameTheUnitWhenAConfigBesideItSilencesTheFormatter() {
    let expected = Ok(vec!["p/src/a.rs".to_string()]);
    let root = empty("silenced");
    fs::create_dir(root.join("p")).expect("folder");
    let config = root.join("p/rustfmt.toml");
    fs::write(config, "disable_all_formatting = true\n").expect("config");
    let result = named(Rustfmt::new(root).unformatted(&[unit("fn  a(){}\n")]));
    assert_eq!(result, expected);
}
