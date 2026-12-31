use super::{Files, States, committed_states};
use crate::scratch::{Run, committed, git};
use gate::checks::application::changes::Changes;
use gate::checks::domain::agents::unfixed;
use gate::checks::infrastructure::out::persistence::GitHistory;
use std::fs;

const PINNABLE: &str = r##"{"environments":[{"name":"l","harness":{"name":"claude-code","version":"2.1.345"},"models":["claude-opus-5-5"],"defined":[]}]}"##;
const WORKFLOW: &str = "- uses: anthropics/claude-code-action@v1\n  with:\n    path_to_claude_code_executable: c\n    claude_args: --model claude-opus-5-5\n";

/// One loose name in each place a harness looks.
const LOOSE: Files = &[
    (".claude/agents/a.md", "---\nmodel: opus\n---\n"),
    (".claude/commands/c.md", "---\nmodel: opus\n---\n"),
    (".claude/settings.json", r#"{"model":"opus"}"#),
    (".claude/skills/s/SKILL.md", "---\nmodel: opus\n---\n"),
    (".github/workflows/w.yml", WORKFLOW),
    (".mcp.json", r#"{"mcpServers":{"a":{"url":"https://x"}}}"#),
    ("fixtures/.mcp.json", "}"),
];

/// The files AGT-4 reports for what a repository holds.
fn loose(states: States) -> Vec<String> {
    let found = GitHistory::new(committed_states(states)).components();
    let violations = unfixed(&found.expect("components")).violations;
    violations
        .into_iter()
        .map(|violation| violation.path)
        .collect()
}

#[test]
fn shouldReportEachFileWhenWhatItNamesCanChange() {
    let expected = vec![
        ".claude/agents/a.md".to_string(),
        ".claude/commands/c.md".to_string(),
        ".claude/settings.json".to_string(),
        ".claude/skills/s/SKILL.md".to_string(),
        ".github/workflows/w.yml".to_string(),
        ".mcp.json".to_string(),
    ];
    let result = loose(States {
        name: "agents-loose",
        base: &[("agents", PINNABLE)],
        change: LOOSE,
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenTheRepositoryHoldsNoAgents() {
    let states = States {
        name: "agents-absent",
        base: &[("notes", "a")],
        change: &[("more", "a")],
    };
    let expected = true;
    let result = GitHistory::new(committed_states(states))
        .components()
        .is_err();
    assert_eq!(result, expected);
}

#[test]
#[cfg(unix)]
fn shouldReportALinkWhenAHarnessLoadsWhatItPointsTo() {
    let root = committed_states(States {
        name: "agents-linked",
        base: &[
            ("agents", PINNABLE),
            ("shared/a.md", "---\nmodel: opus\n---\n"),
        ],
        change: &[("notes", "a")],
    });
    std::os::unix::fs::symlink("shared", root.join(".claude")).expect("link");
    committed(&root);
    let expected = vec![".claude".to_string()];
    let found = GitHistory::new(root).components().expect("components");
    let violations = unfixed(&found).violations.into_iter();
    let result: Vec<String> = violations.map(|violation| violation.path).collect();
    assert_eq!(result, expected);
}

#[test]
#[cfg(unix)]
fn shouldReportTheServerWhenItsScriptIsALink() {
    let root = committed_states(States {
        name: "agents-script-linked",
        base: &[("agents", PINNABLE), ("real", "x")],
        change: &[(".mcp.json", r#"{"mcpServers":{"a":{"command":"./serve"}}}"#)],
    });
    std::os::unix::fs::symlink("real", root.join("serve")).expect("link");
    committed(&root);
    let expected = 1;
    let found = GitHistory::new(root).components().expect("components");
    let result = unfixed(&found).violations.len();
    assert_eq!(result, expected);
}

/// Forced: a user's own ignore rules often leave it out.
#[test]
fn shouldReportTheLocalSettingsWhenTheyAreCommitted() {
    let root = committed_states(States {
        name: "agents-local",
        base: &[("agents", PINNABLE)],
        change: &[("notes", "a")],
    });
    fs::create_dir(root.join(".claude")).expect("folder");
    let local = root.join(".claude/settings.local.json");
    fs::write(local, r#"{"model":"opus"}"#).expect("file");
    git(Run {
        root: &root,
        arguments: &["add", "-f", ".claude/settings.local.json"],
    });
    committed(&root);
    let expected = 1;
    let found = GitHistory::new(root).components().expect("components");
    let result = unfixed(&found).violations.len();
    assert_eq!(result, expected);
}
