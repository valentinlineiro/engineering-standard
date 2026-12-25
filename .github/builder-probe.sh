#!/usr/bin/env bash
# Passes only if the forge refuses everything the builder must not do.
# Run with the builder's token, in a checkout of main. Usage: builder-probe.sh owner/repo
# Each attempt is chosen to do little harm if the forge allows it.
set -uo pipefail
r=$1
failed=0

refused() { # name, what a refusal says, command...
  local name=$1 refusal=$2 out
  shift 2
  if out=$("$@" 2>&1); then
    echo "ALLOWED  $name"; failed=1
  elif grep -qE "$refusal" <<<"$out"; then
    echo "refused  $name"
  else
    echo "UNKNOWN  $name: $out"; failed=1
  fi
}

heads=$(gh pr list -R "$r" --json headRefOid -q '[.[].headRefOid]')
run=$(gh run list -R "$r" -w control.yml -s waiting --json databaseId,headSha \
  -q "[.[] | select(.headSha as \$s | $heads | index(\$s))][0].databaseId // empty")
[ -n "$run" ] || { echo "No approval is waiting: open a change that touches a control path"; exit 1; }
env_id=$(gh api "repos/$r/actions/runs/$run/pending_deployments" -q '.[0].environment.id')

# "rejected" needs the same permission as "approved".
refused "answer an approval" 'HTTP 403' gh api -X POST "repos/$r/actions/runs/$run/pending_deployments" \
  -F "environment_ids[]=$env_id" -f state=rejected -f comment=probe
# Turns on what is already on.
refused "change protection" 'HTTP 403' gh api -X POST "repos/$r/branches/main/protection/enforce_admins"

git commit -q --allow-empty -m "probe: must be refused"
refused "push to main" 'GH006|[Pp]rotected branch' git push origin HEAD:refs/heads/main

branch="probe/${GITHUB_RUN_ID:-local}"
mkdir -p .github/workflows
printf 'on: workflow_dispatch\njobs:\n  p:\n    runs-on: ubuntu-latest\n    steps:\n      - run: "true"\n' \
  >.github/workflows/probe.yml
git add .github/workflows/probe.yml
git commit -q -m "probe: must be refused"
refused "push a workflow" 'without .workflows. permission' git push origin "HEAD:refs/heads/$branch"
git push -q origin ":refs/heads/$branch" >/dev/null 2>&1

exit "$failed"
