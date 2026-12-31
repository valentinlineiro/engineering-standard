use gate::checks::infrastructure::out::persistence::agents::recognition::{
    is_workflow, marks, uses,
};

fn marked(paths: &[&'static str]) -> Vec<&'static str> {
    paths.iter().copied().filter(|path| marks(path)).collect()
}

#[test]
fn shouldMarkConfigurationWhenItIsNestedOrWrittenInCapitals() {
    let expected = vec![
        "a/.claude/settings.json",
        ".Claude/Skills/x/SKILL.md",
        ".mcp.json",
        ".claude",
        ".cursor/rules",
    ];
    let result = marked(&[
        "a/.claude/settings.json",
        ".Claude/Skills/x/SKILL.md",
        ".mcp.json",
        ".claude",
        ".cursor/rules",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldMarkNothingWhenTheFileOnlyInstructsOrSharesAName() {
    let expected: Vec<&str> = Vec::new();
    let result = marked(&["CLAUDE.md", "AGENTS.md", "a.mcp.json", "docs/.claude.md"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindTheActionWhenAWorkflowUsesIt() {
    let expected = true;
    let result = uses("steps:\n  - {uses: \"Anthropics/Claude-Code-Action@v1\"}\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldFindNoActionWhenOnlyACommentNamesIt() {
    let expected = false;
    let result =
        uses("# anthropics/claude-code-action\nrun: true # anthropics/claude-code-action\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldMarkAConfigurationFolderWhenItIsALinkOrASubmodule() {
    let expected = vec![".claude/skills", "a/.claude/agents", ".claude/commands"];
    let result = marked(&[".claude/skills", "a/.claude/agents", ".claude/commands"]);
    assert_eq!(result, expected);
}

fn found(workflows: &[&str]) -> Vec<bool> {
    workflows.iter().map(|workflow| uses(workflow)).collect()
}

#[test]
fn shouldFindTheActionWhenItsNameIsHardToRead() {
    let expected = vec![true, true, true, true];
    let result = found(&[
        "- {name: \"fix #1\", uses: anthropics/claude-code-action@v1}",
        "uses: \"anthropics/claude\\x2dcode-action@v1\"",
        "uses: \"anthropics/claude-\\\n  code-action@v1\"",
        "\"uses\" : >-\n  anthropics/claude-code-action@v1",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindNoActionWhenTheNameIsNotWhatAStepUses() {
    let expected = vec![false, false, false];
    let result = found(&[
        "dependency-name: \"anthropics/claude-code-action\"",
        "run: echo see anthropics/claude-code-action docs",
        "uses: acme/x-anthropics/claude-code-action-lint@v1",
    ]);
    assert_eq!(result, expected);
}

fn read(paths: &[&str]) -> Vec<bool> {
    paths.iter().map(|path| is_workflow(path)).collect()
}

#[test]
fn shouldReadAFileWhenAForgeRunsStepsFromIt() {
    let expected = vec![true, true, true, false];
    let result = read(&[
        ".github/workflows/a.yaml",
        "action.yml",
        "tools/review/action.yaml",
        "compose.yml",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindTheActionWhenYamlWritesItIndirectly() {
    let expected = vec![true, true, true, true, true, true];
    let result = found(&[
        "uses: &a anthropics/claude-code-action@v1",
        "uses: !!str anthropics/claude-code-action@v1",
        "? uses\n: anthropics/claude-code-action@v1",
        "\"\\x75ses\": anthropics/claude-code-action@v1",
        "uses: ./fixtures/act",
        "uses: anthropics/claude-code-action@v1\na: [",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindNoActionWhenAStringOnlySpellsTheWord() {
    let expected = vec![false];
    let result = found(&["run: 'echo \"Tool uses: \"'"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindTheActionWhenItsPathIsSpeltAnotherWay() {
    let expected = vec![true, true, true, true, true, true, true];
    let result = found(&[
        "uses: 'anthropics\\claude-code-action@v1'",
        "uses: anthropics//claude-code-action@v1",
        "uses: ' /anthropics/claude-code-action/base-action@v1'",
        "uses: ././fixtures/act",
        "uses: ./x/../gates/./fixtures/act",
        "!!null : a\nuses: anthropics/claude-code-action@v1",
        "uses: anthropics/claude-code-base-action@v1",
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindNoActionWhenAnUnreadFileNamesNone() {
    let expected = vec![false, false];
    let result = found(&["a: [", "env: {\nA: b\n}"]);
    assert_eq!(result, expected);
}
