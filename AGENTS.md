# AGENTS.md — quanxi

## Load order
1. This file
2. `docs/architecture.md` (contracts)
3. `docs/style.md` (code rules)
4. `pipeline/state.md` (current milestone)

Read all four before editing code.

## Repo
`quanxi` is a single-target inference engine for Qwen2.5-Coder-1.5B-Instruct Q8_0.
Upstream reference: `trymirai/uzu`. Do not copy Metal or legacy code.
`quanxi.toml` is the only place project facts live. Do not hardcode facts here.

## Branches and pipeline
Stages: `references` → `exercise` → `dev` → `main`.
- `references`: clean AI implementation. No `todo!()`. No unused code.
- `exercise`: markdown + puzzle files only. No compiled solutions. Hints are separate.
- `dev`: active milestone work. May contain `todo!()` tracked in `pipeline/state.md`.
- `main`: public. No personal hardware constants. Hardware requirements live in `docs/requirements.md`.

Move only forward. Never edit a branch out of order.
`main` receives squashed milestone merges from `dev`.
`exercise` is derived by diffing `references` against `dev`.

## Commands
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/check-pipeline.sh
./scripts/gate-arch.sh
./scripts/probe-hardware.sh   # only on dev, exercise, references
```

Run all applicable commands before claiming done.

## Architecture contracts (enforced by `scripts/gate-arch.sh`)
- `backends/common` must not import from `backends/vulkan`, `backends/cpu`, or `model`.
- `model` must not import from `backends/vulkan` or `backends/cpu`.
- `runtime` must not import Vulkan or CPU APIs directly. It uses `Backend` traits only.
- `main` must not contain literal hardware constants: no `"RADV"`, no `"RENOIR"`, no `64000`, no `subgroupSize = 64`.
- Every `.rs` file must have a matching entry in `FILEMAP.md`.
- No file may contain `todo!()` unless `pipeline/state.md` lists it.

## Design patterns (from upstream uzu)
- Backend abstraction: a `Backend` trait with associated types for context, buffer, pipeline, kernels.
- Kernel-per-op: one `.slang` file per operation. Shared helpers in `kernel/common/`.
- Build-time codegen: `build.rs` compiles Slang and emits Rust constants from reflection.
- Workspace split: `engine` crate plus `cli` crate. No monolith.
- Compile-time selection: `cfg(feature = "vulkan")`. No runtime backend switching beyond `UZU_BACKEND`-style override.

## Decision tables
| Question | Answer |
|---|---|
| New kernel? | One `.slang` file under `backends/vulkan/kernel/<op>/`; add to FILEMAP; add to `Kernels` trait. |
| New GPU type? | Define in `backends/common/gpu_types/`; generate Slang via `build.rs`; never hand-write the Slang struct. |
| Hardware-specific value? | Probe at runtime. Never hardcode in `main`. Write to `docs/hardware.md` only on dev/exercise/references. |
| Need a new crate? | Only if it has a separate dependency direction. Otherwise a module. |
| Exercise solution? | Lives on `dev`, not `exercise`. `exercise` contains only stubs and hints. |

## Rules (statement, why, gate)
- R1. Every new file is added to `FILEMAP.md` before commit. — No orphan files. — `check-pipeline.sh`.
- R2. `main` contains no personal hardware fingerprints. — Public portability. — `check-pipeline.sh`.
- R3. `exercise` contains no compiled solution. — Learning integrity. — `check-pipeline.sh`.
- R4. `references` contains no `todo!()`. — Clean reference. — `gate-arch.sh`.
- R5. Dependency direction is enforced. — Modularity. — `gate-arch.sh`.
- R6. No warning is suppressed to pass a build. — Quality ratchet. — CI clippy.
- R7. `pipeline/state.md` is updated in the same commit as the work it describes. — Traceability. — `check-pipeline.sh`.

## Exercise workflow (for exercise branch)
1. Read `pipeline/state.md`.
2. Read the reference diff for the current milestone.
3. Write `THEORY.md` as links plus 3–5 questions. Do not lecture.
4. Write `puzzle/` stubs with failing tests.
5. Write `hints.md` with three levels: concept, doc link, pseudocode. Never code.
6. Run `verify.sh`. It must fail before the learner starts.

## Hardware
Never assume a specific GPU. Run `scripts/probe-hardware.sh` and write `docs/hardware.md`.
The only allowed hardware facts in code are runtime queries.
