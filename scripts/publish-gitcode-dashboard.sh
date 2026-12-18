#!/usr/bin/env bash
# Publish one file to an existing, dedicated GitCode site branch. Keep the
# Space configuration and all other files intact. Never check out this tree.
set -euo pipefail
set +x
html=${1:?Usage: publish-gitcode-dashboard.sh PATH_TO_INDEX_HTML}
url=${DASHBOARD_SITE_URL:?Set the HTTPS clone URL of the GitCode site}
branch=${DASHBOARD_SITE_BRANCH:-main}
user=${DASHBOARD_SITE_USER:?Set the GitCode user}
token=${DASHBOARD_SITE_TOKEN:?Set a token with write access to the site}
unset DASHBOARD_SITE_TOKEN DASHBOARD_SITE_USER
fail() { printf 'GitCode dashboard: %s\n' "$*" >&2; exit 2; }
[[ -f "$html" && -s "$html" && ! -L "$html" ]] || fail "missing index.html"
[[ "$url" =~ ^https://(ai\.)?(gitcode|atomgit)\.com/([a-zA-Z0-9_-][a-zA-Z0-9._-]*/)+[a-zA-Z0-9_-][a-zA-Z0-9._-]*\.git$ ]] ||
  fail "expected an HTTPS GitCode clone URL ending in .git, without credentials"
[[ "$branch" != -* ]] && git check-ref-format "refs/heads/$branch" || fail "invalid site branch"
if [[ -n "${ATOMGIT_REPOSITORY:-}" && "$url" == */"$ATOMGIT_REPOSITORY".git ]]; then
  fail "use a separate site repository to avoid a push loop"
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/agent-spec-site.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GIT_TERMINAL_PROMPT=0
cat > "$work/askpass" <<'ASK'
#!/bin/sh
case "$1" in
  Username*) printf '%s\n' "$SITE_USER" ;;
  Password*) printf '%s\n' "$SITE_TOKEN" ;;
  *) exit 1 ;;
esac
ASK
chmod 700 "$work/askpass"
git init --bare -q "$work/repo"
site_git() { git --git-dir="$work/repo" -c core.hooksPath=/dev/null "$@"; }
remote_git() {
  LC_ALL=C GIT_ASKPASS="$work/askpass" SITE_USER="$user" SITE_TOKEN="$token" \
    site_git -c credential.helper= -c http.followRedirects=false "$@"
}
remote_git fetch --quiet --no-tags --depth=1 "$url" "refs/heads/$branch"
site_git read-tree FETCH_HEAD
blob=$(site_git hash-object -w --stdin < "$html")
site_git update-index --add --cacheinfo "100644,$blob,index.html"
tree=$(site_git write-tree)
if [[ "$tree" == "$(site_git rev-parse 'FETCH_HEAD^{tree}')" ]]; then
  echo 'GitCode dashboard already up to date'
  exit 0
fi
commit=$(site_git -c user.name=agent-spec -c user.email=dashboard@users.noreply.gitcode.com \
  commit-tree "$tree" -p FETCH_HEAD -m 'Publish agent-spec dashboard')
remote_git push "$url" "$commit:refs/heads/$branch"
