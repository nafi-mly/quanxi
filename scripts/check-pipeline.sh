#!/usr/bin/env bash
set -euo pipefail

fail=0

# R1: every file under crates/ and scripts/ must be in FILEMAP.md
if [ -f FILEMAP.md ]; then
  while IFS= read -r f; do
    grep -q "$f" FILEMAP.md || { echo "ORPHAN: $f"; fail=1; }
  done < <(find crates scripts docs pipeline -type f 2>/dev/null)
else
  echo "FAIL: FILEMAP.md missing"
  fail=1
fi

# R2: main must not contain personal hardware fingerprints
if git rev-parse --abbrev-ref HEAD 2>/dev/null | grep -q '^main$'; then
  if grep -rE 'RADV|RENOIR|0x1636|subgroupSize = 64' crates/ 2>/dev/null; then
    echo "FAIL: hardware fingerprint in main"
    fail=1
  fi
fi

# R3: exercise must not contain compiled solutions
if git rev-parse --abbrev-ref HEAD 2>/dev/null | grep -q '^exercise$'; then
  if find exercise -type f \( -name '*.rs' -o -name '*.slang' \) -exec grep -l 'fn main' {} \; 2>/dev/null | grep -q .; then
    echo "FAIL: solution code in exercise"
    fail=1
  fi
fi

# R7: pipeline/state.md exists and was modified in last commit if code changed
if [ -f pipeline/state.md ]; then
  if git diff --cached --name-only 2>/dev/null | grep -q '^crates/' && \
     ! git diff --cached --name-only 2>/dev/null | grep -q '^pipeline/state.md'; then
    echo "FAIL: pipeline/state.md not updated with code change"
    fail=1
  fi
else
  echo "FAIL: pipeline/state.md missing"
  fail=1
fi

exit $fail
