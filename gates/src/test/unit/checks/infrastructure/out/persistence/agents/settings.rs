use gate::checks::domain::agents::unfixed;
use gate::checks::infrastructure::out::persistence::agents::settings::named;
use gate::checks::infrastructure::out::persistence::agents::source::Source;

fn reported(text: &str) -> usize {
    let source = Source {
        path: ".claude/settings.json",
        text,
        tree: &[],
    };
    unfixed(&named(source)).violations.len()
}

#[test]
fn shouldReportNothingWhenModelsAndMarketplacesAreFixed() {
    let expected = 0;
    let result = reported(
        r#"{"model":"claude-opus-5-5","env":{"ANTHROPIC_MODEL":"claude-opus-5-5","A":"b"},
        "enabledPlugins":{"p@m":true,"off@n":false},
        "extraKnownMarketplaces":{"m":{"source":{"source":"github","repo":"o/r","ref":"bbf0250c9672175517039bce8e01e0ec1dfc7b23"}}}}"#,
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEachWhenAModelOrPluginIsNotFixed() {
    let expected = 5;
    let result = reported(
        r#"{"model":"opus","fallbackModel":["sonnet"],"env":{"ANTHROPIC_DEFAULT_OPUS_MODEL":"opus"},
        "enabledPlugins":{"p@m":true,"q@official":true},
        "extraKnownMarketplaces":{"m":{"source":{"source":"github","repo":"o/r","ref":"main"}}}}"#,
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheFileWhenItCannotBeRead() {
    let expected = 1;
    let result = reported("../elsewhere.json");
    assert_eq!(result, expected);
}

fn each(texts: &[&str]) -> Vec<usize> {
    texts.iter().map(|text| reported(text)).collect()
}

#[test]
fn shouldReportThePluginWhenItsMarketplaceIsNotHeldAtARef() {
    let expected = vec![1, 1, 1, 1];
    let result = each(&[
        r#"{"enabledPlugins":{"p@m":true},"extraKnownMarketplaces":{"m":{"source":{"source":"github","ref":"main","sha":"bbf0250c9672175517039bce8e01e0ec1dfc7b23"}}}}"#,
        r#"{"enabledPlugins":{"p@m":true},"extraKnownMarketplaces":{"m":{"source":{"source":"url","ref":"bbf0250c9672175517039bce8e01e0ec1dfc7b23"}}}}"#,
        r#"{"enabledPlugins":{"p@bbf0250c9672175517039bce8e01e0ec1dfc7b23":true}}"#,
        r#"{"enabledPlugins":{"p@m":true},"extraKnownMarketplaces":{"m":{"source":{"source":"npm","ref":"bbf0250c9672175517039bce8e01e0ec1dfc7b23"}}}}"#,
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEachModelWhenItIsSetDeeperDown() {
    let expected = vec![1, 1, 1];
    let result = each(&[
        r#"{"hooks":{"Stop":[{"hooks":[{"type":"prompt","model":"haiku"}]}]}}"#,
        r#"{"advisorModel":"opus"}"#,
        r#"{"modelOverrides":{"claude-opus-5-5":"arn:x"}}"#,
    ]);
    assert_eq!(result, expected);
}
