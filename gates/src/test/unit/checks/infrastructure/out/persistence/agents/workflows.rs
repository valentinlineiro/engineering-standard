use gate::checks::domain::agents::unfixed;
use gate::checks::infrastructure::out::persistence::agents::source::Source;
use gate::checks::infrastructure::out::persistence::agents::workflows::named;

const PINNED: &str =
    "- uses: anthropics/claude-code-action@bbf0250c9672175517039bce8e01e0ec1dfc7b23
  with:
    path_to_claude_code_executable: ${{ runner.temp }}/claude
    claude_args: >-
      --model claude-opus-5-5
";

fn reported(text: String) -> usize {
    let source = Source {
        path: ".github/workflows/w.yml",
        text: &text,
        tree: &[],
    };
    unfixed(&named(source)).violations.len()
}

fn each(texts: &[String]) -> Vec<usize> {
    texts.iter().cloned().map(reported).collect()
}

#[test]
fn shouldReportNothingWhenActionHarnessAndModelsAreFixed() {
    let expected = 0;
    let result = reported(format!(
        "{PINNED}      --fallback-model=claude-haiku-5-5
      --add-dir ${{{{ runner.temp }}}}/request
  env:
    ANTHROPIC_DEFAULT_HAIKU_MODEL: &m claude-haiku-5-5
    OTHER_MODEL: opus
- uses: actions/setup-java@v4
  with:
    settings: s.xml
"
    ));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEachStepWhenItDoesNotFixWhatItRuns() {
    let expected = vec![1, 1, 1, 1, 2];
    let result = each(&[
        PINNED.replace("bbf0250c9672175517039bce8e01e0ec1dfc7b23", "v1"),
        PINNED.replace("--model claude-opus-5-5", "--verbose"),
        PINNED.replace("path_to_claude_code_executable", "x"),
        format!(
            "{PINNED}- uses: anthropics/claude-code-action@bbf0250c9672175517039bce8e01e0ec1dfc7b23 # --model claude-opus-5-5\n  with:\n    path_to_claude_code_executable: c\n- run: echo --model claude-opus-5-5\n"
        ),
        "- uses: anthropics/claude-code-action@bbf0250c9672175517039bce8e01e0ec1dfc7b23\n"
            .to_string(),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEachModelWhenItIsAnAliasInAnyYamlForm() {
    let expected = vec![1, 1, 1, 1, 1];
    let result = each(&[
        format!("{PINNED}      --fallback-model claude-opus-5-5,sonnet\n"),
        format!("{PINNED}  env: {{ ANTHROPIC_MODEL: opus }}\n"),
        format!("{PINNED}  env:\n    ANTHROPIC_MODEL : opus\n"),
        format!("{PINNED}  env:\n    CLAUDE_CODE_SUBAGENT_MODEL: ${{{{ vars.MODEL }}}}\n"),
        format!("{PINNED}- run: echo \"ANTHROPIC_MODEL=opus\" >> $GITHUB_ENV\n"),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportWhatCannotBeReadWhenAStepLoadsIt() {
    let expected = vec![1, 1, 1, 1, 1, 1, 1, 1, 1];
    let result = each(&[
        format!("{PINNED}      --mcp-config s.json\n"),
        format!("{PINNED}      --plugin-url=https://x/y.zip\n"),
        format!("{PINNED}      ${{{{ vars.EXTRA }}}}\n"),
        format!("{PINNED}      --mcp-con\\fig s.json\n"),
        format!("{PINNED}    plugins: a@b\n"),
        format!("{PINNED}    settings: s.json\n"),
        format!("{PINNED}    path_to_bun_executable: /tmp/bun\n"),
        format!("{PINNED}  env: ${{{{ fromJSON(vars.ENV) }}}}\n"),
        "uses: anthropics/claude-code-action@v1\n: [".to_string(),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenNoStepRunsAHarness() {
    let expected = 0;
    let result = reported("- run: claude --model opus\n  env:\n    ANTHROPIC_MODEL: opus\n".into());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheStepWhenItHidesWhatItRuns() {
    let expected = vec![1, 1, 1, 1, 1, 1, 1, 1, 1];
    let result = each(&[
        PINNED.replace(
            "--model claude-opus-5-5",
            "--append-system-prompt \"say --model x\"",
        ),
        PINNED.replace("--model claude", "# --model claude"),
        format!("{PINNED}      ${{{{ runner.temp && vars.EXTRA }}}}\n"),
        format!("{PINNED}      --mcp${{X}}-config s.json\n"),
        format!("{PINNED}    Plugins: a@b\n"),
        format!("{PINNED}    model: claude-opus-5-5\n"),
        format!("{PINNED}    claude_env: \"A: b\"\n"),
        format!("{PINNED}    plugin_marketplaces: https://x/y.git\n    !!null : a\n"),
        PINNED.replace("${{ runner.temp }}/claude", "''"),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenOrdinaryStepsSitBesideTheHarness() {
    let expected = vec![0, 0, 0, 0];
    let result = each(&[
        format!("{PINNED}- run: echo VERSION=1 >> \"$GITHUB_ENV\"\n"),
        format!("{PINNED}- uses: a/b@v1\n  with:\n    env: production\n"),
        format!(
            "{PINNED}      --add-dir ${{{{runner.temp}}}}/r\n      --append-system-prompt \"never pass --settings\"\n"
        ),
        format!("{PINNED}    plugins: ''\n    settings:\n"),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEachModelWhenItIsNotWrittenPlainly() {
    let expected = vec![1, 0, 1];
    let result = each(&[
        format!("{PINNED}  env:\n    ANTHROPIC_MODEL: 5\n"),
        format!("{PINNED}      --fallback-model \"claude-opus-5-5\"\n"),
        format!("{PINNED}---\nenv:\n  ANTHROPIC_MODEL: opus\n"),
    ]);
    assert_eq!(result, expected);
}
