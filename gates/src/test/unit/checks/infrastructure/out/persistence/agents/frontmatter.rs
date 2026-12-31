use gate::checks::domain::agents::unfixed;
use gate::checks::infrastructure::out::persistence::agents::frontmatter::named;
use gate::checks::infrastructure::out::persistence::agents::source::Source;

fn reported(text: &str) -> usize {
    let source = Source {
        path: ".claude/agents/a.md",
        text,
        tree: &[],
    };
    unfixed(&named(source)).violations.len()
}

#[test]
fn shouldReportNothingWhenTheModelIsInheritedOrFixed() {
    let expected = 0;
    let result = reported("---\nmodel: inherit\n---\nmodel: opus\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheModelWhenItIsAnAlias() {
    let expected = 1;
    let result = reported("---\nname: a\nmodel: \"opus\"\n---\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenThereIsNoFrontmatter() {
    let expected = 0;
    let result = reported("model: opus\n");
    assert_eq!(result, expected);
}

fn each(texts: &[&str]) -> Vec<usize> {
    texts.iter().map(|text| reported(text)).collect()
}

#[test]
fn shouldReportTheAliasWhenYamlWritesItAnotherWay() {
    let expected = vec![1, 1, 1, 1, 1, 1];
    let result = each(&[
        "---\nmodel : opus\n---\n",
        "---\n\"model\": opus\n---\n",
        "---\nmodel:\n  opus\n---\n",
        "---\n{name: a, model: opus}\n---\n",
        "---\n  name: a\n  model: opus\n---\n",
        "---\nmodel: [\n---\n",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAFixedModelCarriesAComment() {
    let expected = vec![0, 0];
    let result = each(&[
        "---\nmodel: claude-opus-5-5 # pinned\n---\n",
        "---\nmodel: inherit # x\n---\n",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheHeaderWhenItHoldsMoreThanOneMappingCanShow() {
    let expected = vec![1, 1, 1, 1];
    let result = each(&[
        "---\n<<: {model: opus}\n---\n",
        "---\nname: a\n...\nmodel: opus\n---\n",
        "---\n!!null : a\nmodel: opus\n---\n",
        "---\nmodel: 5\n---\n",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAnUnreadHeaderSetsNoModel() {
    let expected = vec![0, 0, 0];
    let result = each(&[
        "---\ndescription: Use when: reviewing the data model\n---\n",
        "---\nargument-hint: [a] [b]\n---\n",
        "---\nmodel:\n---\n",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheServersWhenTheHeaderDefinesThem() {
    let expected = vec![1, 1, 0, 0];
    let result = each(&[
        "---\nmcpServers:\n  - a:\n      command: npx\n      args: [s]\n---\n",
        "---\nmcpServers: {a: {url: 'https://x'}}\n---\n",
        "---\nmcpServers: [a, b]\n---\n",
        "---\nmcpServers:\n---\n",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheHeaderWhenWhatItLoadsIsDeeperOrUnread() {
    let expected = vec![1, 1, 0];
    let result = each(&[
        "---\ndescription: Use when: x\nmcpServers:\n  - s: {command: npx}\n---\n",
        "---\nhooks: {Stop: [{hooks: [{type: prompt, model: haiku}]}]}\n---\n",
        "---\nmcpServers: {}\n---\n",
    ]);
    assert_eq!(result, expected);
}
