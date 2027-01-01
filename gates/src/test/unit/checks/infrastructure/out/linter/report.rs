use crate::kit::told::told;
use gate::checks::infrastructure::out::linter::report::{errors, found};

const DISALLOWED: &str = r#"{"reason":"compiler-message","message":{"code":{"code":"clippy::disallowed_methods"},"message":"use of a disallowed method `core::result::Result::ok`","spans":[{"is_primary":true,"file_name":"src/a.rs","line_start":3,"text":[{"text":"    load().ok();"}]}]}}"#;
const UNBOUND: &str = r#"{"reason":"compiler-message","message":{"code":{"code":"clippy::let_underscore_must_use"},"message":"non-binding `let` on an expression with `#[must_use]` type","spans":[{"is_primary":true,"file_name":"src/a.rs","line_start":2,"text":[{"text":"    let _ = load();"}]}]}}"#;
const CALLED: &str = r#"{"reason":"compiler-message","message":{"code":{"code":"clippy::let_underscore_must_use"},"message":"non-binding `let` on a result of a `#[must_use]` function","spans":[{"is_primary":true,"file_name":"src/a.rs","line_start":2,"text":[{"text":"    let _ = count();"}]}]}}"#;
const OTHER: &str = r#"{"reason":"compiler-message","message":{"code":{"code":"dead_code"},"message":"never used","spans":[]}}"#;
const BUILT: &str = r#"{"reason":"build-finished","success":true}"#;

fn lines(report: &str) -> Result<Vec<String>, String> {
    let found = told(found(report));
    found.map(|found| {
        let found = found.into_iter();
        let said =
            found.map(|found| format!("{}:{} {}", found.path, found.mark.line, found.mark.text));
        said.collect()
    })
}

#[test]
fn shouldTellTheLineWhenAMethodIsDisallowed() {
    let expected = Ok(vec!["src/a.rs:3 load().ok();".to_string()]);
    let result = lines(DISALLOWED);
    assert_eq!(result, expected);
}

#[test]
fn shouldTellTheLineWhenAResultIsBoundToNothing() {
    let expected = Ok(vec!["src/a.rs:2 let _ = load();".to_string()]);
    let result = lines(UNBOUND);
    assert_eq!(result, expected);
}

#[test]
fn shouldTellNothingWhenTheValueIsNoType() {
    let expected = Ok(Vec::new());
    let result = lines(&[CALLED, OTHER, BUILT].join("\n"));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenTheReportIsNotRead() {
    let expected: Result<Vec<String>, String> =
        Err("expected value at line 1 column 1".to_string());
    let result = lines("warning: not a message");
    assert_eq!(result, expected);
}

const FAILED: &str = r#"{"reason":"compiler-message","message":{"level":"error","message":"cannot find function","spans":[]}}"#;

#[test]
fn shouldTellTheCauseWhenTheCompilerNamesAnError() {
    let expected = Ok(vec!["cannot find function".to_string()]);
    let result = told(errors(&[BUILT, FAILED].join("\n")));
    assert_eq!(result, expected);
}
