use super::architecture::read;
use crate::kit::messages;
use gate::checks::domain::product::doubles;

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(doubles(&read(files)).violations)
}

const DOUBLE: &str = "src/test/doubles/store.rs";
const FAKE: &str = "src/main/a/infrastructure/out/db/fakes/store.rs";
const BRANCHING: &str = "fn put(on: bool) {\n    if on {\n        self.0.push(1);\n    }\n}\n";
const CLOSURE: &str = "fn put() {\n    self.0.push(|| 1);\n}\n";
const CALLING: &str = "fn put() {\n    go();\n}\n";
const KEEPING: &str = "fn put(&self) -> Option<Order> {\n    self.0.borrow_mut().insert(\"a\".to_string(), Order::new());\n    Some(self.0.borrow().get(\"a\").clone())\n}\n";
const REACHING: &str = "fn put() {\n    fs::remove(\"a\");\n}\n";
const LOOKALIKE: &str = "fn put() {\n    MyDuration::from_secs(1);\n}\n";
const LOCKING: &str = "fn put(&self) {\n    self.0.lock().push(String::from(\"a\"));\n}\n";
const WRITTEN: &str = "fn all() -> Vec<String> {\n    vec![Duration::from_secs(1)]\n}\n";

#[test]
fn shouldReportTheDoubleWhenItBranches() {
    let expected = vec!["line 1: a double holds no control flow"];
    let result = told(&[(DOUBLE, BRANCHING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheDoubleWhenItHoldsACallback() {
    let expected = vec!["line 2: a double holds no control flow"];
    let result = told(&[(DOUBLE, CLOSURE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheDoubleWhenItCallsOutsideTheList() {
    let expected = vec!["line 2: a double may not call `go`"];
    let result = told(&[(DOUBLE, CALLING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheDoubleOnlyKeepsAndReturns() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(DOUBLE, KEEPING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheDoubleOnlyMakesValues() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(DOUBLE, WRITTEN)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAFakeBranches() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(FAKE, BRANCHING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheDoubleWhenItCallsAFunctionNamedLikeAMapMethod() {
    let expected = vec!["line 2: a double may not call `remove`"];
    let result = told(&[(DOUBLE, REACHING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheDoubleWhenItCallsALookalikeOfAListedPath() {
    let expected = vec!["line 2: a double may not call `from_secs`"];
    let result = told(&[(DOUBLE, LOOKALIKE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheDoubleLocksAndKeeps() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(DOUBLE, LOCKING)]);
    assert_eq!(result, expected);
}
