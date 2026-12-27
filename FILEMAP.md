# FILEMAP

Every file in this repository must appear here. No orphan files.
Format: `path — owner — purpose — branch(es)`

## Root
- `AGENTS.md` — agent contract — all branches
- `quanxi.toml` — project config — all branches
- `FILEMAP.md` — this file — all branches
- `Cargo.toml` — workspace manifest — dev, main, references
- `rust-toolchain.toml` — toolchain pin — dev, main, references
- `.gitignore` — ignore rules — all branches

## Pipeline
- `pipeline/state.md` — milestone ledger — all branches

## Docs
- `docs/architecture.md` — system contracts — all branches
- `docs/requirements.md` — hardware gate — main
- `docs/style.md` — code style — all branches
- `docs/hardware.md` — probed hardware — dev, exercise, references
- `docs/milestones.md` — milestone definitions — dev, exercise, references
- `docs/next.md` — post-v1 roadmap — main, dev

## Scripts
- `scripts/probe-hardware.sh` — hardware probe — all branches
- `scripts/check-pipeline.sh` — pipeline gate — all branches
- `scripts/gate-arch.sh` — architecture gate — all branches
- `scripts/bootstrap-github.sh` — GitHub bootstrap — all branches

## Hooks and CI
- `.githooks/pre-commit` — local gate — all branches
- `.github/workflows/ci.yml` — CI gate — all branches

## Engine (created later by agent)
- `crates/quanxi-engine/Cargo.toml` — engine crate — dev, references
- `crates/quanxi-engine/build.rs` — build script — dev, references
- `crates/quanxi-engine/build/` — build-time codegen — dev, references
- `crates/quanxi-engine/src/` — engine source — dev, references
- `crates/quanxi-engine/src/backends/common/` — backend traits — dev, references
- `crates/quanxi-engine/src/backends/vulkan/` — Vulkan backend — dev, references
- `crates/quanxi-engine/src/backends/cpu/` — CPU reference — dev, references
- `crates/quanxi-engine/src/backends/vulkan/kernel/` — Slang kernels — dev, references
- `crates/quanxi-engine/src/model/` — GGUF and Qwen2.5 — dev, references
- `crates/quanxi-engine/src/runtime/` — engine and session — dev, references
- `crates/quanxi-cli/` — `qx` binary — dev, references

## Exercise
- `exercise/` — markdown and puzzle files only — exercise branch
