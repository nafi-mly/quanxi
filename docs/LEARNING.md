# Learning pipeline

How work proceeds in `quanxi`. Any session (human + AI) follows this so the project
stays consistent across days, tools, and AI assistants. Software structure follows
`docs/DESIGN.md`.

## The loop (per milestone, reference-first)

```
REFERENCE -> RUN/EXPECT -> GRILL -> READING + EXERCISES -> STEP AWAY -> QUIZ -> BUILD -> VERIFY -> WRITE-UP -> DONE
```

1. **REFERENCE** — before the user studies or builds a slice, the AI writes the
   smallest working, tested reference of that milestone under `references/M<n>/` on the
   `references` branch (never on `main` / `crates/` / `apps/`). It runs against the real
   model and saves the expected output (`references/M<n>/expected-output.txt`). Source
   is visible from the start; the user pledges not to copy-paste, only to read,
   understand, then rewrite in their own words.
2. **RUN / EXPECT** — the AI gives the user the exact command + expected output to run
   and inspect. This anchors what "done" looks like before any theory.
3. **GRILL** — the AI diagnoses the user's *working mental model* against the behavior
   they just saw: what happens, why, what breaks if X, trace a value/shape. Reasoning
   questions only, no field-name/constant trivia; guessing and "no idea" are fine.
   Gaps decide the reading list.
4. **READING + EXERCISES** — AI assigns targeted reading (specific chapters/sections
   from books, 1–2 web references, and relevant local source like `llama.cpp`/`uzu`)
   plus small fill-in-the-blank puzzles in `exercises/M<n>/`. Exercises are extracted
   from the reference slice and directly assemble the pieces the milestone needs, with
   inline hints (what to search, which concept to recall). Added to `PROGRESS.md`.
5. **STEP AWAY** — user reads and does exercises in `scratch/M<n>/` (gitignored) for
   minutes or days, no AI help. Normal and expected.
6. **QUIZ** — AI asks closed-book questions on the reading/exercises before real code.
   Failed quiz = re-read the specific section / another exercise / different
   explanation, not a grade.
7. **BUILD** — user writes the slice for real in `crates/`/`apps/`. AI reviews, hints,
   points at the failing line; never edits those dirs during BUILD or pastes solutions
   unless explicitly asked.
8. **VERIFY** — tests pass and real numbers are measured (logit parity, tokens/sec,
   bandwidth). Milestone gate must pass.
9. **WRITE-UP** — user writes `docs/journal/M<n>.md` in their own words: what it does,
   how, measured results. Content for videos/blog posts later.
10. **DONE** — update `PROGRESS.md`, commit, next slice.

## Reference implementations & exercises

- **Where:** `references/M<n>/` on the `references` branch only; never `main`. The AI may
  edit/write there. `main` contains only the user-written implementation in `crates/`
  and `apps/`.
- **What:** minimal, idiomatic to our design docs, builds and runs standalone or against
  the engine workspace, tests plus `expected-output.txt`. Small enough to read in one
  sitting.
- **Visibility:** source visible immediately (no sealing). The user's commitment: do not
  copy-paste; read, understand, rewrite. If the user is stuck, they may read it — then
  explain and rewrite.
- **Exercises:** on the `exercises` branch, `exercises/M<n>/`: README + puzzle files
  with `todo!()` holes, inline hints, and tests, plus the user's answers under
  `exercises/M<n>/solutions/` (local throwaway work stays in `scratch/`).
- **Order:** reference first -> diagnosis -> reading/exercises -> quiz -> own build.

## Branches

| Branch | Holds | Who writes | Lifecycle |
|--------|-------|-----------|-----------|
| `main` | Public product only: onboarding `README.md`, `crates/`, `apps/`, `LICENSE`, stable docs (`AGENTS.md`, `docs/DESIGN.md`, `docs/LEARNING.md`, `docs/journal/`). No `PROGRESS.md`, no exercises, no experiments. | User, by merging `dev` at the VERIFY gate (plus README/docs upkeep) | Permanent |
| `dev` | Full live state: current milestone code, experiments, `docs/PROGRESS.md` | User (AI assists/reviews) | After gate merge, reset to `main` and reuse for next milestone |
| `references` | Only `references/M<n>/` (tested reference + expected output) on top of current `main` | AI | Recreated from `main` at each milestone start; never merged |
| `exercises` | Only `exercises/M<n>/` (puzzle specs + user's answers under `solutions/`) on top of current `main` | User (specs by AI) | Recreated from `main` at each milestone start; never merged |

Sync rules:
- `main` only advances by merging `dev` at VERIFY (or README/doc upkeep). AI never
  commits directly to `main`.
- `dev` is reset to `main` after each merge, then used for the next milestone.
- `references` and `exercises` are rebuilt from the new `main` before each milestone,
  so their diff against `main` contains only their own folder. Never carry stale docs
  or old code across.
- `scratch/` stays local (gitignored) for throwaway work.

Where state lives: **`docs/PROGRESS.md` exists only on `dev`**. Exercises (specs and
answers) live only on `exercises`. If you are on `main`, read state with
`git show dev:docs/PROGRESS.md` and check out `dev` to work.

## Phase contract

| Phase | AI does | User does | Exit when | `PROGRESS.md` update |
|-------|---------|-----------|-----------|----------------------|
| REFERENCE | Write + test minimal slice in `references/M<n>/` (references branch), save expected output | — | It builds and runs on the real model | Record branch/path + command |
| RUN/EXPECT | Point user at command + expected output | Run, look | User saw real result | Record what was shown |
| GRILL | Ask 4–6 mental-model/reasoning questions (no trivia) | Answer honestly, guess allowed | Gaps identified | Record gaps |
| READING + EXERCISES | Assign exact readings + puzzle exercises with hints | Step away, read, answer exercises on `exercises` branch | User returns | Record readings + exercises |
| QUIZ | Closed-book questions, evaluate | Answer without notes | Basics solid (or re-read) | Record quiz result |
| BUILD | Review, hint, question; never edit `crates/`/`apps/` | Write slice in own words | Slice implemented | Record what was built, problems |
| VERIFY | Check tests/measurements, run parity | Run tests/benchmarks | Gate passes | Record numbers |
| WRITE-UP | Review note for accuracy | Write `docs/journal/M<n>.md` | Note exists | Link note |
| DONE | Confirm gate + commit | Commit | All checked | Mark milestone done, next |

## Maintaining these docs (fresh-session contract)

Any AI joining checks out `dev` (or reads `git show dev:docs/PROGRESS.md` if only
`main` is checked out) and reads, in order: `AGENTS.md` -> `docs/DESIGN.md` ->
`docs/LEARNING.md` -> `docs/PROGRESS.md`, then states the current milestone, phase, and
next action before doing anything else. Work and doc-state commits happen on `dev`;
`main` is updated only by merging `dev` at the VERIFY gate.

- **`docs/PROGRESS.md` (on `dev`) is updated on every phase change.** Never leave it
  stale. If an update is skipped, say so.
- **AI may append to `docs/PROGRESS.md`** (phase, readings, exercises, quiz, build notes,
  measurements, what clicked/confused, next action).
- **AI may amend `docs/LEARNING.md`** when reality diverges (gate unclear, slice needs
  splitting, source map wrong) and must note the change + reason in the progress log.
- **AI may amend `docs/DESIGN.md`** when a design decision changes, and appends a D-entry
  to its Decision log.
- **`AGENTS.md` rules change only on explicit user request.**
- Never mark a milestone `DONE` without passing its gate with evidence (tests/numbers).
- Keep `main` clean: the user's own verified implementation only. Reference solutions
  stay on `references`; development + progress state on `dev`; specs + answers on
  `exercises`.

## Vertical slice map

Each milestone is a thin slice through every layer, not "theory for a month first".

| # | Slice | End state | Gate |
|---|-------|-----------|------|
| M0 | GGUF parse | CLI prints header, metadata summary, tensor directory for the Qwen2.5 model | Parsed fields + tensor names/shapes/types/offsets match expected Qwen2.5-Coder-1.5B Q8_0 layout |
| M1 | Quant blocks + dequant | Q8_0 blocks decode to f32 correctly | Dequantized values match reference/known checks within tolerance |
| M2 | Tokenizer | Text -> token ids -> text roundtrip from GGUF vocab/merges | Tokenization matches llama.cpp on fixed prompts |
| M3 | One-token forward | Prompt -> logits; argmax matches reference | Greedy next-token argmax matches llama.cpp on 3 prompts |
| M4 | KV cache + sampling | Multi-token generation, coherent output | "It works": CLI generates coherent text end to end — first demoable version |
| M5 | CPU perf | AVX2/rayon/quantized matvec | Measure GB/s and tokens/sec; beat scalar baseline substantially |
| M6 | Vulkan backend | Compute kernels through ash (+ Slang build codegen), uzu-like backend boundary | One or more layers on GPU, results match CPU, measured speed |

Stretch ideas (only after M6): Q4_K/Q6_K, more Qwen2-family architectures, paged KV
cache, continuous batching, structured output, OpenAI-compatible server, upstream
contributions to uzu.

## Reading sources

Books are in `~/nafi-vault/3-resources/books-pdfs/heavy-meal/`. Read assigned chapters
only — these are reference texts, not cover-to-cover goals.

| File | Title | Use for |
|------|-------|---------|
| `1-csapp.pdf` | Computer Systems: A Programmer's Perspective | Memory hierarchy, floating point, virtual memory (M3, M5) |
| `2-perf-analysis-cpu-tuning.pdf` | Performance Analysis and Tuning on Modern CPUs | SIMD, cache effects, multithreading, profiling (M5) |
| `3-pmpp.pdf` | Programming Massively Parallel Processors | GPU execution model, memory coalescing, occupancy (M6, selective) |
| `4-rust-atomic-locks.pdf` | Rust Atomics and Locks | Concurrency primitives, async/queues (M5, stretch batching) |
| `5-mlir-toy-tutorial.pdf` | MLIR Toy Tutorial | Optional compiler rabbit hole; not required for this engine |
| `6-optimizing-compiler.pdf` | Engineering a Compiler | Optional; skip unless compiler questions come up |
| `7-ai-systems-perf-eng.pdf` | AI Systems Performance Engineering | Roofline, LLM inference perf, attention/KV-cache optimization (M4-M6) |

Design reference: *A Philosophy of Software Design* (Ousterhout) — summarized in
`docs/DESIGN.md`.

Web/local references used along the way:
- `~/nafi-vault/1-projects/open-source/llama2.c` (`run.c`) — minimal forward pass.
- `~/nafi-vault/1-projects/open-source/llama.cpp` — GGUF reference + parity target.
- `~/nafi-vault/1-projects/open-source/uzu` — architecture reference (see `AGENTS.md`).
- GGUF spec (ggml-org/ggml docs/gguf.md), Qwen2.5 config/model card, Karpathy "Let's
  build GPT" and `llm.c`, Vulkan compute tutorials, Khronos Vulkan spec, Slang docs.
