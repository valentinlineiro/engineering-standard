use crate::kit::messages;
use gate::checks::domain::change::{Change, Parts, Records};

fn touching(paths: &[&str]) -> Change {
    Change::new(Parts {
        paths: paths.iter().map(|path| path.to_string()).collect(),
        records: Records::default(),
        control: Vec::new(),
        sizes: Vec::new(),
    })
}

#[test]
fn shouldReportMixWhenIntentChangesWithCode() {
    let expected = vec!["changes together with code under src/"];
    let result = messages(touching(&["journeys", "app/src/a.rs"]).check().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenIntentChangesAlone() {
    let expected: Vec<String> = Vec::new();
    let result = messages(
        touching(&["docs/product.md", "README.md"])
            .check()
            .violations,
    );
    assert_eq!(result, expected);
}
