//! What the committed tool servers of Claude Code run.

use super::settings::unreadable_file;
use super::source::{Claim, Source};
use crate::checks::domain::agents::{Form, Named};
use serde_json::Value;

const CONTAINERS: [&str; 2] = ["docker", "podman"];
const RUNNERS: [&str; 4] = ["npx", "bunx", "uvx", "pipx"];
/// What may come before the package a runner takes.
const HARMLESS: [&str; 2] = ["-y", "--yes"];
/// The one runner that takes `run` as a subcommand, not as a package.
const WITH_SUBCOMMAND: &str = "pipx";
const SUBCOMMAND: &str = "run";
/// What may come before the image of a container, alone and with a value.
const PLAIN: [&str; 5] = ["run", "-i", "--interactive", "--rm", "--init"];
const VALUED: [&str; 2] = ["-e", "--env"];
/// How a script of the tree is written.
const IN_THE_TREE: [&str; 2] = ["./", "${CLAUDE_PROJECT_DIR}/"];
const DIGEST: &str = "@sha256:";

pub fn named(source: Source<'_>) -> Vec<Named> {
    let file: Value = serde_json::from_str(source.text).unwrap_or_default();
    let Some(servers) = file["mcpServers"].as_object() else {
        return source.claimed(vec![unreadable_file()]);
    };
    let runs = servers.values().map(|server| {
        let source = &source;
        runs(Server { server, source })
    });
    source.claimed(runs.collect())
}

struct Server<'held> {
    server: &'held Value,
    source: &'held Source<'held>,
}

/// What names the content the server runs, and how it could be fixed.
fn runs(asked: Server<'_>) -> Claim {
    let Server { server, source } = asked;
    if let Some(url) = server["url"].as_str() {
        return Claim::loose(url);
    }
    let command = server["command"].as_str().unwrap_or_default();
    let mut prefixes = IN_THE_TREE.iter();
    let script = prefixes.find_map(|prefix| command.strip_prefix(prefix));
    script.map_or_else(
        || started(server),
        |script| {
            claim_if(Candidate {
                identifier: command,
                pinned: source.holds(script),
                form: Form::Snapshot,
            })
        },
    )
}

fn started(server: &Value) -> Claim {
    let command = server["command"].as_str().unwrap_or_default();
    let arguments = server["args"].as_array().into_iter().flatten();
    let arguments: Vec<&str> = arguments.filter_map(Value::as_str).collect();
    let started = Started {
        command,
        arguments: &arguments,
    };
    if CONTAINERS.contains(&command) {
        return image(started);
    }
    package(started)
}

struct Started<'held> {
    command: &'held str,
    arguments: &'held [&'held str],
}

/// The first argument that is neither a flag known here nor its value.
fn image(started: Started<'_>) -> Claim {
    let Started { command, arguments } = started;
    let mut arguments = arguments.iter();
    while let Some(argument) = arguments.next() {
        if VALUED.contains(argument) {
            arguments.next();
        } else if !PLAIN.contains(argument) {
            let pinned = !argument.starts_with('-') && argument.contains(DIGEST);
            return claim_if(Candidate {
                identifier: argument,
                pinned,
                form: Form::Commit,
            });
        }
    }
    Claim::loose(command)
}

fn package(started: Started<'_>) -> Claim {
    let Started { command, arguments } = started;
    let is_before = |argument: &&&str| {
        let is_subcommand = command == WITH_SUBCOMMAND && **argument == SUBCOMMAND;
        is_subcommand || HARMLESS.contains(argument)
    };
    let package = arguments.iter().find(|argument| !is_before(argument));
    let package = package.filter(|_| RUNNERS.contains(&command));
    let Some(package) = package else {
        return Claim::loose(command);
    };
    // A variable lets the environment choose the package.
    let pinned = !package.starts_with('-') && !package.contains('$');
    claim_if(Candidate {
        identifier: package,
        pinned,
        form: Form::Package,
    })
}

struct Candidate<'held> {
    identifier: &'held str,
    pinned: bool,
    form: Form,
}

/// The candidate judged by its form, unless its writing already rules it out.
fn claim_if(candidate: Candidate<'_>) -> Claim {
    let Candidate {
        identifier,
        pinned,
        form,
    } = candidate;
    Claim {
        identifier: identifier.to_string(),
        form: if pinned { form } else { Form::Unfixable },
    }
}
