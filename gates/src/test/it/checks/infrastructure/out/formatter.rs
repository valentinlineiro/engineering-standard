use crate::scratch::empty;
use gate::checks::application::formatter::Formatter;
use gate::checks::domain::product::{Facts, Source, Unit};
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

fn unformatted(found: Sample<'_>) -> Option<Vec<String>> {
    let Sample { root, text } = found;
    let formatter = Rustfmt::new(empty(root));
    formatter.unformatted(&[unit(text)]).ok()
}

#[test]
fn shouldNameTheUnitWhenRustfmtWouldChangeIt() {
    let expected = Some(vec!["p/src/a.rs".to_string()]);
    let result = unformatted(Sample {
        root: "changed",
        text: "fn  a(){}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNameNothingWhenTheUnitIsFormatted() {
    let expected = Some(Vec::new());
    let result = unformatted(Sample {
        root: "formatted",
        text: "mod gone;\n\nfn a() {}\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenTheUnitDoesNotParse() {
    let expected = None;
    let result = unformatted(Sample {
        root: "unparsed",
        text: "fn {\n",
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNameTheUnitWhenAConfigBesideItSilencesTheFormatter() {
    let expected = Some(vec!["p/src/a.rs".to_string()]);
    let root = empty("silenced");
    fs::create_dir(root.join("p")).expect("folder");
    let config = root.join("p/rustfmt.toml");
    fs::write(config, "disable_all_formatting = true\n").expect("config");
    let result = Rustfmt::new(root).unformatted(&[unit("fn  a(){}\n")]).ok();
    assert_eq!(result, expected);
}
