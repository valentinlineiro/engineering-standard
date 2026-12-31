use gate::checks::domain::shared::ReadError;
use gate::checks::infrastructure::out::persistence::agents::listing::defined;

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
    let expected = "agents: not a JSON object";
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
