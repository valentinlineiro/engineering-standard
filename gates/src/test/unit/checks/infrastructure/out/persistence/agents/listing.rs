use gate::checks::domain::agents::unfixed;
use gate::checks::domain::shared::ReadError;
use gate::checks::infrastructure::out::persistence::agents::listing::{defined, named};
use gate::checks::infrastructure::out::persistence::agents::source::Source;

const LISTED: &str = r##"{"environments":[{"name":"b","harness":{"name":"h","version":"1.0.0"},"models":["m"],"tools":[],"skills":[],"plugins":[],"servers":[],"network":[],"secrets":[],"stop":"s","defined":["a.yml"]},{"name":"l","harness":{"name":"h","version":"1.0.0"},"models":[],"defined":[]}]}"##;
const NONE: &str = r##"{"environments":[]}"##;
const PROSE: &str = "the builder";
const STRANGE: &str = r##"{"environments":[{"name":"l","harness":{"name":"h","version":"1","sha":"x"},"models":[],"defined":[]}]}"##;
const REPEATED: &str = r##"{"environments":[{"name":"l","harness":{"name":"h","version":"1"},"models":[],"defined":["a"],"defined":[]}]}"##;
const UNSTOPPABLE: &str = r##"{"environments":[{"name":"b","harness":{"name":"h","version":"1"},"models":[],"tools":[],"skills":[],"plugins":[],"servers":[],"network":[],"secrets":[],"defined":["a.yml"]}]}"##;
const MISTYPED: &str = r##"{"environments":[{"name":"l","harness":{"name":"h","version":"1"},"models":[],"defined":"a.yml"}]}"##;

fn fault(text: &str) -> String {
    let refused = defined(text).err();
    refused
        .map(|error: ReadError| error.message)
        .unwrap_or_default()
}

#[test]
fn shouldGiveThePathsOfEveryEnvironmentWhenTheFileIsWhole() {
    let expected = Ok(vec!["a.yml".to_string()]);
    let result = defined(LISTED);
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseTheFileWhenItNamesNoEnvironment() {
    let expected = "agents: names no environment";
    let result = fault(NONE);
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseTheFileWhenItIsNotAnObject() {
    let expected = "agents: not a JSON object: expected ident at line 1 column 2";
    let result = fault(PROSE);
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseTheFileWhenAFieldIsUnknown() {
    let expected = "agents: unknown field sha";
    let result = fault(STRANGE);
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseTheFileWhenAKeyIsRepeated() {
    let expected = "agents: a key is repeated";
    let result = fault(REPEATED);
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseTheFileWhenADefinedEnvironmentStatesNoStop() {
    let expected = "agents: b: no stop";
    let result = fault(UNSTOPPABLE);
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseTheFileWhenDefinedIsNotAList() {
    let expected = "agents: l: no defined";
    let result = fault(MISTYPED);
    assert_eq!(result, expected);
}

const PINNABLE: &str = r##"{"environments":[{"name":"l","harness":{"name":"claude-code","version":"2.1.345"},"models":["claude-opus-5-5"],"plugins":["p@bbf0250c9672175517039bce8e01e0ec1dfc7b23"],"servers":["s@1.2.3"],"skills":["./skills/a","b@bbf0250c9672175517039bce8e01e0ec1dfc7b23"],"defined":[]}]}"##;
const LOOSE: &str = r##"{"environments":[{"name":"l","harness":{"name":"claude-code","version":"latest"},"models":["opus"],"plugins":["p@v1"],"servers":["skills"],"skills":["./skills/absent"],"defined":[]}]}"##;

fn reported(text: &str) -> usize {
    let tree = ["skills/a/SKILL.md".to_string()];
    let source = Source {
        path: "agents",
        text,
        tree: &tree,
    };
    let found = named(source).expect("readable");
    unfixed(&found).violations.len()
}

fn refusal(text: &str) -> String {
    let source = Source {
        path: "agents",
        text,
        tree: &[],
    };
    let refused = named(source).err();
    refused.map(|error| error.message).unwrap_or_default()
}

#[test]
fn shouldReportNothingWhenEveryListedNameIsFixed() {
    let expected = 0;
    let result = reported(PINNABLE);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEachListedNameWhenItCanChange() {
    let expected = 5;
    let result = reported(LOOSE);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenNoAdapterReadsTheHarness() {
    let expected = "agents: no adapter reads the harness h";
    let result = refusal(LISTED);
    assert_eq!(result, expected);
}
