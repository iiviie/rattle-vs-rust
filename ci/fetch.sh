#!/bin/bash
# Clones the pinned Rattle commit to $RATTLE_ROOT and lets its bootstrap be split across machines.
set -euo pipefail
here=$(dirname "$(realpath "$0")")
source "$here/rattle.env"
: "${RATTLE_ROOT:=$HOME/rattle}"
git init -q "$RATTLE_ROOT"
cd "$RATTLE_ROOT"
git fetch -q --depth 1 "$RATTLE_REPO" "$RATTLE_COMMIT"
git checkout -q FETCH_HEAD
[ "$(git rev-parse HEAD)" = "$RATTLE_COMMIT" ]

# The only changes to Rattle's own files. They decide where a step runs, and not what it computes.
# 1. `each` can run a share of its calls and then stop the script with status 86.
cat >> rattle/bootstrap/modules.sh <<'PATCH'

eval "whole_$(declare -f each)"
each() {
  if [ "$1" = "${SHARD_FN:-}" ]; then
    awk -v n="${SHARDS:-1}" -v k="${SHARD:--1}" '(NR - 1) % n == k' | whole_each "$@"
    exit 86
  fi
  whole_each "$@"
}
PATCH
# 2. assemble.sh keeps the results of an earlier run of the same inputs.
python3 - <<'PATCH'
path = "rattle/bootstrap/assemble.sh"
text = open(path).read()
old = """rm -f _* Survey* Entries* Piece* Count src/{StepSurvey,StepPiece,Entries}*
sed -Ei '/Survey|Piece|Entries|Compiled/d' src/Lib.antt
"""
assert text.count(old) == 1
new = "if [ \"${RESUME_ASSEMBLE:-}\" ]; then rm -f Survey*.lines; sed -Ei '/Compiled/d' src/Lib.antt; else\n" + old + "fi\n"
open(path, "w").write(text.replace(old, new))
PATCH
git diff --stat
