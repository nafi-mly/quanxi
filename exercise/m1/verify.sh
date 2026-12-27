#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
exec cargo test --manifest-path "$script_dir/puzzle/Cargo.toml" "$@"
