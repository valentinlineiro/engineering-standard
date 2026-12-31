use gate::checks::infrastructure::out::persistence::declaration;
use gate::checks::infrastructure::out::persistence::markdown::Source;

const WHOLE: &str = r##"{"source":{"ref":"#63","defect":false},"asked":"a","done":[{"criterion":"c","evidence":"e"}],"scope":["gates/"],"decision":"d"}"##;
const BARE: &str = "{}";
const MISSPELT: &str = r##"{"source":{"ref":"#63","defct":true},"asked":"a","done":[{"criterion":"c","evidnce":"e"}],"scope":["gates/"],"decison":"d"}"##;
const BLANK: &str =
    r##"{"source":{"ref":" ","defect":"yes"},"asked":"","done":[{}],"scope":[""]}"##;
const PROSE: &str = "what was asked";
const REPEATED: &str = r##"{"source":{"ref":"#63"},"asked":"a","done":[{"criterion":"c"}],"scope":["docs/"],"scope":["gates/"]}"##;
const NESTED: &str = r##"{"source":{"ref":"#63"},"asked":"a","done":[{"criterion":"c","criterion":"d"}],"scope":["gates/"]}"##;
const MISTYPED: &str = r##"{"source":{"ref":"#63"},"asked":"a","done":[{"criterion":"c","evidence":7}],"scope":["gates/"],"dependencies":"none","replaces":[5],"lesson":{},"decision":[]}"##;

fn faults(text: &str) -> Vec<String> {
    let source = Source {
        path: "changes/63.json".to_string(),
        text: text.to_string(),
    };
    declaration(source).faults
}

#[test]
fn shouldFindNoFaultWhenTheRecordIsWhole() {
    let expected: Vec<String> = Vec::new();
    let result = faults(WHOLE);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindEachMissingFieldWhenTheRecordIsEmpty() {
    let expected = vec!["no source", "no asked", "no done criterion", "no scope"];
    let result = faults(BARE);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindEachStrangeFieldWhenOneIsMisspelt() {
    let expected = vec![
        "unknown field decison",
        "unknown field defct",
        "unknown field evidnce",
    ];
    let result = faults(MISSPELT);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindEachFieldWhenItsValueIsBlank() {
    let expected = vec![
        "defect is not true or false",
        "no source",
        "no asked",
        "no done criterion",
        "no scope",
    ];
    let result = faults(BLANK);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindOneFaultWhenTheRecordIsNotAnObject() {
    let expected = vec!["not a JSON object: expected value at line 1 column 1"];
    let result = faults(PROSE);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindOneFaultWhenAKeyIsRepeated() {
    let expected = vec!["a key is repeated"];
    let result = faults(REPEATED);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindOneFaultWhenANestedKeyIsRepeated() {
    let expected = vec!["a key is repeated"];
    let result = faults(NESTED);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindEachFieldWhenItsTypeIsWrong() {
    let expected = vec![
        "lesson is not text",
        "decision is not text",
        "dependencies is not a list of text",
        "replaces is not a list of text",
        "evidence is not text",
    ];
    let result = faults(MISTYPED);
    assert_eq!(result, expected);
}
