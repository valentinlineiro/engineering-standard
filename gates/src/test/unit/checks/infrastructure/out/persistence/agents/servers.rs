use gate::checks::domain::agents::unfixed;
use gate::checks::infrastructure::out::persistence::agents::servers::named;
use gate::checks::infrastructure::out::persistence::agents::source::Source;

fn reported(servers: &str) -> usize {
    let text = format!(r#"{{"mcpServers":{{{servers}}}}}"#);
    let tree = ["tools/serve".to_string()];
    let source = Source {
        path: ".mcp.json",
        text: &text,
        tree: &tree,
    };
    unfixed(&named(source)).violations.len()
}

#[test]
fn shouldReportNothingWhenEachServerIsFixed() {
    let expected = 0;
    let result = reported(
        r#""a":{"command":"npx","args":["-y","@s/a@1.2.3"]},
        "b":{"command":"uvx","args":["b==1.2.3"]},
        "c":{"command":"docker","args":["run","-i","img@sha256:ae700e8ead0ca546017716bb07d708b13647de63e0cb9218eed14f3ec59139d6"]},
        "d":{"command":"./tools/serve"}"#,
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEachServerWhenWhatItRunsCanChange() {
    let expected = 6;
    let result = reported(
        r#""a":{"url":"https://x/mcp"},
        "b":{"command":"npx","args":["-y","a"]},
        "c":{"command":"npx","args":["--with","x","a@1.2.3"]},
        "d":{"command":"docker","args":["run","img:1"]},
        "e":{"command":"node","args":["s.js"]},
        "f":{"command":"./node_modules/.bin/f"}"#,
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheFileWhenItCannotBeRead() {
    let expected = 1;
    let result = reported("}");
    assert_eq!(result, expected);
}

fn each(servers: &[&str]) -> Vec<usize> {
    servers.iter().map(|server| reported(server)).collect()
}

#[test]
fn shouldReportTheServerWhenAnArgumentOnlyLooksLikeItsPin() {
    let expected = vec![1, 1, 1, 1, 1];
    let result = each(&[
        r#""a":{"command":"docker","args":["run","--label","b=x@sha256:ae700e8ead0ca546017716bb07d708b13647de63e0cb9218eed14f3ec59139d6","evil:latest"]}"#,
        r#""a":{"command":"npx","args":["-y","run","a@1.2.3"]}"#,
        r#""a":{"command":"npx","args":["${PKG:-a}@1.2.3"]}"#,
        r#""a":{"command":"docker","args":["--label=x@sha256:ae700e8ead0ca546017716bb07d708b13647de63e0cb9218eed14f3ec59139d6"]}"#,
        r#""a":{"command":"./tools/absent"}"#,
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAnotherRunnerOrFormFixesTheServer() {
    let expected = vec![0, 0, 0, 0];
    let result = each(&[
        r#""a":{"command":"podman","args":["run","--rm","-i","-e","A","img@sha256:ae700e8ead0ca546017716bb07d708b13647de63e0cb9218eed14f3ec59139d6","x"]}"#,
        r#""a":{"command":"pipx","args":["run","a==1.2.3"]}"#,
        r#""a":{"command":"bunx","args":["--yes","a@1.2.3"]}"#,
        r#""a":{"command":"${CLAUDE_PROJECT_DIR}/tools/serve"}"#,
    ]);
    assert_eq!(result, expected);
}

fn whole(text: &str) -> usize {
    let source = Source {
        path: ".mcp.json",
        text,
        tree: &[],
    };
    unfixed(&named(source)).violations.len()
}

fn wholes(texts: &[&str]) -> Vec<usize> {
    texts.iter().map(|text| whole(text)).collect()
}

#[test]
fn shouldReportTheFileWhenItHoldsNoServersObject() {
    let expected = vec![1, 1];
    let result = wholes(&[r#"{"a":{"command":"npx"}}"#, r#"{"mcpServers":[]}"#]);
    assert_eq!(result, expected);
}
