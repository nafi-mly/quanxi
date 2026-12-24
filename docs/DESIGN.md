# Software design

How `quanxi` is structured and why. Read this before adding or moving code. It follows
the ideas in *A Philosophy of Software Design* (Ousterhout): **deep modules with simple
interfaces, information hiding, and complexity is incremental — stop it early.**

## Principles

1. **Deep modules.** Each module exposes a small interface and hides a lot of work
   behind it. Callers should not need to know internal layouts.
2. **Information hiding.** GGUF byte layout lives in `gguf`; quant block layout lives in
   `tensor`; kernel math lives in `backends`. Nothing reaches around those boundaries.
3. **Define errors out of existence.** Where possible, make invalid states unrepresentable
   (typed offsets, validated headers, newtypes) instead of scattering checks.
4. **Different layer, different abstraction.** CLI passes arguments and prints; engine
   parses, computes, returns. No model math in the CLI, no `println!` in the engine.
5. **Comments explain what is not obvious** — units, layout, invariants, why. No running
   commentary of the code.
6. **Design changes get a log entry.** Append to the Decision log below when structure,
   interfaces, or ownership change.

## Dependency direction

```
apps/quanxi-cli  ->  crates/quanxi-engine  ->  backends (cpu now, vulkan at M6)
```

- `model` / `forward` / `kv_cache` call through the backend boundary; they never import
  concrete CPU or Vulkan kernels directly.
- `backends/*` know about `tensor` types; `tensor` knows nothing about backends.
- `gguf` knows bytes and metadata; it does not know about Qwen2 or attention.
- No cycles. If two modules need each other, one owns the shared type and the other
  consumes it.

## Module map

| Module | Owns | Hides | Must not |
|--------|------|-------|----------|
| `gguf` | File reading, header/metadata/tensor directory | GGUF versioning, string/array encoding, offsets | Know model math or dtype semantics beyond tag ids |
| `tensor` | DType ids, Q8_0 block layout, dequantization, shapes | Block byte layout, scale math | Do file I/O or allocations of whole models |
| `tokenizer` | Vocabulary, merges, encode/decode | BPE merge algorithm details | Know about matrices |
| `model` | Qwen2 config, tensor name -> typed weight map | Weight names, per-layer layout | Run forward passes |
| `forward` | Transformer pass, layer loop, logits | Working buffer reuse | Own backend implementation details |
| `kv_cache` | Key/value storage and indexing | Memory layout, later paging | Know sampling |
| `sample` | Temperature/top-k/top-p, RNG | Probability transforms | Touch model weights |
| `backends/mod.rs` | Backend trait boundary | Concrete buffers/queues/threads | Contain kernels |
| `backends/cpu` | Reference kernels (scalar first, then AVX2/rayon) | SIMD widths, thread pool | Know layer order |
| `backends/vulkan` | `ash` device, buffers, pipelines, Slang codegen bridge | Vulkan synchronization | Expose raw Vulkan handles to model code |
| `apps/quanxi-cli` | Argument parsing, output formatting, exit codes | Nothing engine-related | Implement inference logic |

## Interfaces (grow with milestones, do not pre-build)

- M0: `gguf::read_metadata(path)`, `gguf::read_tensor_directory(path)` -> plain Rust
  structs/enums. Errors are typed `Result`s with the offending offset/name in context.
- M1: `tensor::Q8_0` block (newtype over `[u8; 34]` or equivalent) + `dequantize`.
- M3+: a `Backend` trait whose methods are operations (matvec, rope, rmsnorm, attention,
  softmax, ...); CPU is the reference implementation. Vulkan implements the same trait.
- Keep the trait small per milestone; add methods when a slice needs them.

## File and function size rules

- One responsibility per file. If a file needs "and" to describe it, split it.
- A file that passes ~300-400 lines or has two reasons to change -> propose a split in
  `docs/PROGRESS.md` before doing it.
- `mod.rs` contains declarations and re-exports, not logic.
- Functions should do one thing; names state the result (`parse_header`, `dequantize_row`),
  not the process (`do_parse`).
- No `unwrap()`/`expect()` on model-derived data; use `Result` and `?`. Panics are only
  for broken invariants in our own code.
- Use `#[cfg(test)]` unit tests next to the module they test; integration/parity tests
  live in `crates/quanxi-engine/tests/`.

## Structure growth

Start small and split when a milestone adds a real reason:

- Presently: module files in `crates/quanxi-engine/src/`.
- When `model.rs` grows config + loading + Qwen2 specifics, split into `config/` and
  `encodable_block/` as uzu does.
- When a CPU kernel file gets multiple kernels, make `backends/cpu/kernel/<name>.rs`.
- When Vulkan arrives, add `backends/vulkan/{device,buffers,pipelines,kernels}` and the
  Slang build step; never dump the backend into one file.
- Do not create empty crates/directories ahead of need.

## Decision log

Append-only; newest at the bottom.

- **D1 — Workspace shape mirrors uzu.** `crates/quanxi-engine` + `apps/quanxi-cli`,
  edition 2024, nightly pinned. Gives us uzu's boundaries without copying its legacy crates.
- **D2 — Scalar reference first.** CPU kernels are plain safe Rust until correctness is
  proven against llama.cpp; SIMD/threading only after M4 works.
- **D3 — `references` branch for AI reference solutions.** `main` contains only the
  user-written implementation; tested reference implementations live under `references/M<n>/`
  on a separate branch so they never pollute history and can be published later.
- **D4 — Backend boundary before Vulkan.** Model/forward code must not depend on CPU
  types before the Vulkan backend exists, or M6 becomes a rewrite.
- **D5 — Reference-first learning workflow.** Each milestone's reference is built,
  tested and visible on the `references` branch (`references/M<n>/`) before diagnosis,
  readings and exercises. Exercises are holes extracted from that reference. `main`
  keeps only the user's own rewrite.
- **D6 — Branch workflow.** `main` is the public product: verified slices, onboarding
  README, stable docs — no `PROGRESS.md`, no exercises, no experiments. `dev` holds live
  state (`docs/PROGRESS.md`) + development and is reset to `main` after each gate merge.
  `references` (`references/M<n>/`) and `exercises` (`exercises/M<n>/`) are recreated
  from `main` each milestone and never merged. AI never commits directly to `main`.
