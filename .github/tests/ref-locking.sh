#!/usr/bin/env bash
set -euo pipefail

qel=$1
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo"
git init -q
git -c user.name=ci -c user.email=ci@qel.dev commit -qm first --allow-empty
old=$(git rev-parse HEAD)
git -c user.name=ci -c user.email=ci@qel.dev commit -qm second --allow-empty
new=$(git rev-parse HEAD)
ref=refs/heads/locking
git update-ref "$ref" "$old"

# Simulate Git holding the lock with a pending value.
lock=".git/$ref.lock"
printf '%s\n' "$new" > "$lock"
if "$qel" update-ref "$ref" "$new" "$old"; then
    echo "qel updated a locked ref" >&2
    exit 1
fi
if "$qel" update-ref -d "$ref"; then
    echo "qel deleted a locked ref" >&2
    exit 1
fi
"$qel" pack-refs --all
test "$(cat "$lock")" = "$new"
test "$(cat ".git/$ref")" = "$old"
test "$(git show-ref --verify --hash "$ref")" = "$old"
if grep -Fq "$ref.lock" .git/packed-refs; then
    echo "qel packed an in-progress ref update" >&2
    exit 1
fi

mv "$lock" ".git/$ref"
if "$qel" update-ref "$ref" "$old" "$old"; then
    echo "qel accepted a stale old value" >&2
    exit 1
fi
test ! -e "$lock"
test "$(git show-ref --verify --hash "$ref")" = "$new"
"$qel" update-ref "$ref" "$old" "$new"
test "$(git show-ref --verify --hash "$ref")" = "$old"
