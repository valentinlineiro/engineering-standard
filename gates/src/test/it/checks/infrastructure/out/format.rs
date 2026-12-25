use crate::scratch::empty;
use gate::checks::application::formatter::Formatter;
use gate::checks::domain::product::Unit;
use gate::checks::infrastructure::out::format::Rustfmt;

fn unit(text: &str) -> Unit {
    Unit {
        path: "src/a.rs".to_string(),
        root: String::new(),
        name: "src/a.rs".to_string(),
        edition: "2024".to_string(),
        text: text.to_string(),
    }
}

fn unformatted(found: (&str, &str)) -> Option<Vec<String>> {
    let formatter = Rustfmt::new(empty(found.0));
    formatter.unformatted(&[unit(found.1)]).ok()
}

#[test]
fn shouldNameTheUnitWhenRustfmtWouldChangeIt() {
    let expected = Some(vec!["src/a.rs".to_string()]);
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
