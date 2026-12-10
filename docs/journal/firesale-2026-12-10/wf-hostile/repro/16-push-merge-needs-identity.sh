#!/usr/bin/env bash
# Annoying: wf return --push runs git merge with no identity fallback.
# With no git identity, a merge that needs a commit is reported as "does not merge cleanly".
# This script does not rebuild the whole lab. It shows the merge command itself.
# The integration test that fails for the same reason is
# divergent_push_is_refused_and_a_valid_extension_is_accepted in tests/lab_0423.rs.
set -euo pipefail
say() { printf '%s\n' "$*"; }
dir="$(mktemp -d)"
bare="$dir/origin.git"
work="$dir/work"
git init -q --bare "$bare"
git init -q -b main "$work"
git -C "$work" -c user.name=t -c user.email=t@wf.work.local commit -q --allow-empty -m start
git -C "$work" remote add origin "$bare"
git -C "$work" push -q origin main
git -C "$work" checkout -q -B returns
git -C "$work" push -q origin returns
# A second commit so the merge is not a fast-forward from a detached tip.
git -C "$work" checkout -q -B side main
echo x >"$work/x.txt"
git -C "$work" add x.txt
git -C "$work" -c user.name=t -c user.email=t@wf.work.local commit -q -m side
git -C "$work" checkout -q returns
echo y >"$work/y.txt"
git -C "$work" add y.txt
git -C "$work" -c user.name=t -c user.email=t@wf.work.local commit -q -m returns-extra
say "EXPECTED: git merge can finish when wf supplies an identity, or wf says identity is missing"
set +e
out="$(env -u GIT_AUTHOR_NAME -u GIT_AUTHOR_EMAIL -u GIT_COMMITTER_NAME -u GIT_COMMITTER_EMAIL \
  GIT_CONFIG_GLOBAL=/tmp/empty-gitconfig GIT_CONFIG_NOSYSTEM=1 \
  git -C "$work" merge -q --no-edit side 2>&1)"
ec=$?
set -e
say "ACTUAL: git merge exit $ec"
# Do not print an email if git mentions one.
if printf '%s\n' "$out" | grep -qi 'who you are\|empty ident'; then
  say "ACTUAL: merge failed for lack of an identity, which wf reports as 'does not merge cleanly'"
  exit 1
fi
printf '%s\n' "$out" | head -n 5
exit 0
