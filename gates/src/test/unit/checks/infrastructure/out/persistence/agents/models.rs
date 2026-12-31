use gate::checks::infrastructure::out::persistence::agents::models::is_snapshot;

fn snapshots(models: &[&'static str]) -> Vec<&'static str> {
    models
        .iter()
        .copied()
        .filter(|model| is_snapshot(model))
        .collect()
}

#[test]
fn shouldHoldWhenTheIdIsDatedOrOfADatelessGeneration() {
    let expected = vec![
        "claude-haiku-4-5-20251001",
        "claude-opus-5-5",
        "claude-sonnet-4-6",
        "claude-fable-5",
        "claude-opus-5-5[1m]",
    ];
    let result = snapshots(&[
        "claude-haiku-4-5-20251001",
        "claude-opus-5-5",
        "claude-sonnet-4-6",
        "claude-fable-5",
        "claude-opus-5-5[1m]",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotHoldWhenTheIdIsAnAlias() {
    let expected: Vec<&str> = Vec::new();
    let result = snapshots(&[
        "opus",
        "sonnet[1m]",
        "default",
        "opusplan",
        "claude-opus-4",
        "claude-opus-4-5",
        "claude-3-5-sonnet-latest",
        "${{",
        "claude-x-12345678",
        "claude-3-7",
        "claude-opus-5-+7",
    ]);
    assert_eq!(result, expected);
}
