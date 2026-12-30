use crate::kit::messages;
use gate::checks::domain::change::{Change, Parts, Records};

fn touching(path: &str) -> Change {
    Change::new(Parts {
        paths: vec![path.to_string()],
        records: Records::default(),
        control: vec![
            "# comment".to_string(),
            "gates/".to_string(),
            "journeys".to_string(),
        ],
        sizes: Vec::new(),
    })
}

#[test]
fn shouldEscalateWhenPathIsUnderAControlFolder() {
    let expected = vec!["control path changed"];
    let result = messages(touching("gates/Cargo.toml").escalations().violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldEscalateNothingWhenPathOnlySharesAPrefix() {
    let expected: Vec<String> = Vec::new();
    let result = messages(touching("journeys.md").escalations().violations);
    assert_eq!(result, expected);
}

fn unlisted() -> Change {
    Change::new(Parts {
        paths: Vec::new(),
        records: Records::default(),
        control: Vec::new(),
        sizes: Vec::new(),
    })
}

#[test]
fn shouldEscalateWhenTheListIsEmpty() {
    let expected = vec!["no control paths listed on the base"];
    let result = messages(unlisted().escalations().violations);
    assert_eq!(result, expected);
}
