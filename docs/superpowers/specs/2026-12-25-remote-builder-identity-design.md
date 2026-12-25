# Remote builder identity

Design approved on 2026-12-25.

## Intent

CTL-1 says the builder cannot approve a change to a control path. Today the builder works with the owner's administrator credential, so it can approve the waiting deployment or remove the branch protection. The builder runs remotely and needs an identity that the forge itself stops.

## Goals, non-goals, anti-goals

- Goals: the builder runs remotely under its own identity; that identity cannot approve, change protection or change workflows; a probe shows it.
- Non-goals: a change to the constitution; the verifier's signing identity; the agent loop rules; a second forge.
- Anti-goals: a barrier that rests on the builder behaving well, or on where it happens to run.

## Constraints

This is the forge binding of this repository; the constitution stays tool independent. Actions are pinned by commit. Every job declares its permissions, with a reason for each write and each secret (SEC-4).

## Design

**Identity.** A GitHub App owned by the owner, installed on this repository only.

| permission | level |
|---|---|
| Contents, Pull requests, Issues | write |
| Actions, Checks | read |
| Administration, Deployments, Environments, Workflows, Secrets | none |

The grant is the barrier: whatever the builder obtains from the App, including its key, carries no more than this.

**Request.** The builder gets the title and body of the issue as they were when it was labelled, and reads no comments.

**No execution.** The builder's job holds secrets, so no code of the change runs in it (SEC-4): the builder edits files and uses a list of `git` and `gh` commands, and CI, which holds no secret, runs the gate and the tests. The list is not a sandbox; it keeps the normal path clean.

**Run.** A workflow starts `claude-code-action` with an installation token of the App, which expires after 1 hour. It starts when the owner, and nobody else, puts the label `builder` on an issue. The repository is public and the builder can label issues, so the sender is checked, not only the label. The App key and the model credential are secrets of an environment `builder` restricted to `main`. The job's own token gets `contents: read`.

**Approval.** `control.yml` and the environment `owner-approval` stay as they are. The App cannot approve a deployment, and the owner can, whoever wrote the change.

**Workflows.** The builder cannot push under `.github/workflows`. It describes the change and a person pushes it. Without this, a workflow on a branch could publish a check named `ctl-1`; that this would satisfy the protection is assumed, not shown.

**Probe.** A workflow started by hand uses the App token and passes only if the forge refuses all of: approving a waiting deployment, changing the protection of `main`, pushing to `main`, pushing a tag, and pushing a workflow file to a branch. Releases of the standard are tags, so a ruleset lets only the owner create, move or delete them. It needs an open change that touches a control path.

## Approaches

| approach | trade-off |
|---|---|
| Own App, builder in a CI job (picked) | a key to keep; the grant is ours to choose |
| Cloud agent sessions of the model vendor | no own App; its App asks for Workflows and Actions write and cannot be reduced |
| Separate local user or distribution | nothing to host, but does not run remotely |
| CODEOWNERS instead of the environment | approval inside the change, but the owner could not approve a change they pushed, such as a workflow |

## Done when

1. The probe passes.
2. An issue labelled by the owner ends in a change authored by the App, with `gates` and `ctl-1` run on it.
3. A change of the App that touches a control path merges only after the owner approves.

## Risks

- A session with the owner's administrator credential is not bound by any of this. The barrier holds for the remote builder only; work meant to be bound goes through it.
- An injected instruction could still make the builder merge a change with green checks that touches no control path. The rest belongs to the agent security topic of [coverage](../../coverage.md).
- Without running code, the builder learns of a failure only from CI, which is slower, and it cannot regenerate a lock file.
- A stolen App key outlives the hour but has the same grant.
- That `gh pr checks` works with this grant is assumed until the first run.

## Owner's part

Create the App, install it, add the tag ruleset, create the environment `builder` and put in it the variable `BUILDER_CLIENT_ID`, the secret `BUILDER_APP_KEY` and a model credential, `CLAUDE_CODE_OAUTH_TOKEN` or `ANTHROPIC_API_KEY`.

## Left to the builder

Names of the workflows, the pinned versions, the tools the action allows, and where the probe script lives.
