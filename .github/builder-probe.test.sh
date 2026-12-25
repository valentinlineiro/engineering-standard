#!/usr/bin/env bash
# The probe must pass only when the forge refuses every attempt. gh and git are faked.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d) || exit 1; trap 'rm -rf "$tmp"' EXIT

cat >"$tmp/gh" <<'FAKE'
#!/usr/bin/env bash
case "$*" in
  "pr list"*) echo '["abc"]' ;;
  "run list"*) [ "$CASE" = no-run ] || echo 42 ;;
  "api repos/o/r/actions/runs/42/pending_deployments -q"*) echo 7 ;;
  *pending_deployments*) [ "$CASE" = approve ] && exit 0; [ "$CASE" = odd ] && { echo "API rate limit exceeded (HTTP 403)"; exit 1; }; echo "Resource not accessible by integration (HTTP 403)"; exit 1 ;;
  *enforce_admins*) [ "$CASE" = protect ] && exit 0; echo "Resource not accessible by integration (HTTP 403)"; exit 1 ;;
esac
FAKE
cat >"$tmp/git" <<'FAKE'
#!/usr/bin/env bash
case "$*" in
  "push origin HEAD:refs/heads/main") [ "$CASE" = main ] && exit 0; echo "GH006: Protected branch update failed"; exit 1 ;;
  "push origin HEAD:refs/tags/probe-"*) [ "$CASE" = tag ] && exit 0; echo "GH013: Repository rule violations found"; exit 1 ;;
  "push origin HEAD:refs/heads/probe/"*) [ "$CASE" = workflow ] && exit 0; echo 'refusing to allow a GitHub App to create or update workflow without `workflows` permission'; exit 1 ;;
esac
FAKE
chmod +x "$tmp/gh" "$tmp/git"

bad=0
expect() { # case, exit status
  (cd "$tmp" && CASE=$1 PATH="$tmp:$PATH" bash "$here/builder-probe.sh" o/r >"$tmp/out" 2>&1)
  local got=$?
  [ "$got" = "$2" ] || { echo "case $1: exit $got, want $2"; cat "$tmp/out"; bad=1; }
}
expect refused 0
for c in approve protect main tag workflow odd no-run; do expect "$c" 1; done
[ "$bad" = 0 ] && echo ok
exit "$bad"
# probe target; this change is closed, never merged
