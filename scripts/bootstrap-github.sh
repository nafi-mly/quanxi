#!/usr/bin/env bash
set -euo pipefail

REPO="${1:-quanxi}"
DESC="building inference engine (kinda nervous...)"
VIS="${VISIBILITY:-public}"

command -v gh >/dev/null || { echo "gh missing"; exit 1; }
gh auth status >/dev/null || { echo "run: gh auth login"; exit 1; }
test -f AGENTS.md || { echo "AGENTS.md missing"; exit 1; }

git rev-parse --is-inside-work-tree >/dev/null 2>&1 || git init -b main

git add -A
git commit -m "chore: seed quanxi pipeline" || true

gh repo create "$REPO" \
  --"$VIS" \
  --description "$DESC" \
  --source=. \
  --remote=origin \
  --push

for b in dev exercise references; do
  git checkout -b "$b" main
  git push -u origin "$b"
done

git checkout main
git config core.hooksPath .githooks

echo "created: $(gh repo view --json url -q .url)"
echo "next: protect main and enable required CI check"
