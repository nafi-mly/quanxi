# Learning pipeline

How work proceeds in `quanxi`. Any session (human + AI) follows this so the project
stays consistent across days, tools, and AI assistants. Software structure follows
`docs/DESIGN.md`.

## The loop (per milestone)

```
GRILL  ->  READING + EXERCISES  ->  STEP AWAY  ->  QUIZ  ->  BUILD  ->  VERIFY  ->  WRITE-UP  ->  DONE
```

1. **GRILL** — AI probes your *working mental model*: what happens, why a design is
   that way, what breaks if X is wrong, trace a value/shape. Reasoning questions, not
   field-name/constant trivia — those are learned from the reading and checked at QUIZ.
   Guessing and "no idea" are expected; gaps decide what to read.
2. **READING + EXERCISES** — based on gaps, AI assigns a short reading list (specific
   chapters/sections from the books below plus 1-2 web references, each with a one-line
   goal) **and** small code exercises for the Rust/syntax/API muscle memory the slice
   needs. Both are added to `docs/PROGRESS.md`.
3. **STEP AWAY** — you read, think, and write the exercise answers yourself for minutes
   or days, no AI help needed. This is a normal, expected phase.
4. **QUIZ** — AI asks closed-book questions on the reading/exercises before any code.
   A failed quiz just means re-read the section, do another exercise, or ask for a
   different explanation. Don't build the slice until the basics are solid.
5. **BUILD** — you write the slice in `crates/` or `apps/`. AI reviews code, asks
   guiding questions, points at the failing line/concept. AI never edits `crates/` or
   `apps/` during BUILD, and does not paste full solutions unless you explicitly ask.
6. **VERIFY** — run tests and measure real numbers (logit parity, tokens/sec, bandwidth).
   The milestone-specific gate must pass.
7. **WRITE-UP** — short note in `docs/journal/M<n>.md` in your own words: what this slice
   does, how it works, what was measured. This is material for videos/blog posts later.
8. **DONE** — update `docs/PROGRESS.md`, commit, move to the next slice.

## Code exercises & reference solutions

The user is building Rust/systems muscle memory, so each milestone has a small
exercise track alongside the books:

- **Exercises** live in `exercises/M<n>/` (tracked): a `README.md` with 2-4 tiny tasks
  and a runnable check (`cargo test`/`rustc --test` or a shell check). They target the
  exact Rust features the milestone needs (M0: `Cursor`/byte reads, `u32`/`i32`
  endianness, enums, `Result`/`?`, small structs). The user writes answers in
  `scratch/` (gitignored) and the AI reviews them like any other code.
- **Reference implementations** live on the `references` branch under `references/M<n>/`.
  The AI may write them there and verify they build/test — outside `main` so history
  stays the user's own work.
- **Order:** attempt first. A reference is unlocked after the user's attempt, or earlier
  if the user explicitly says "I'm stuck, show me". Using the reference means reading it,
  understanding it, then writing the real version in your own words — not copy-paste.

## Phase contract

| Phase | AI does | User does | Exit when | `PROGRESS.md` update |
|-------|---------|-----------|-----------|----------------------|
| GRILL | Ask 4-6 mental-model/reasoning questions (no trivia, no theory dump) | Answer honestly, guess allowed | Gaps identified | Record gaps |
| READING + EXERCISES | Assign chapters/articles + exercises, one-line goals | Step away and read/write | User returns | Record readings + exercises assigned |
| QUIZ | Ask closed-book questions, evaluate | Answer without notes | Basics solid (or re-read) | Record quiz questions/result |
| BUILD | Review, hint, question; never edit `crates/`/`apps/` | Write the slice | Slice implemented | Record what was built, problems |
| VERIFY | Check tests/measurements, run parity | Run tests/benchmarks | Gate passes | Record numbers |
| WRITE-UP | Review note for accuracy | Write `docs/journal/M<n>.md` | Note exists | Link note |
| DONE | Confirm gate + commit | Commit | All checked | Mark milestone done, set next |

## Maintaining these docs (fresh-session contract)

Any AI joining reads, in order: `AGENTS.md` -> `docs/DESIGN.md` ->
`docs/LEARNING.md` -> `docs/PROGRESS.md`, then states the current milestone, phase, and
next action before doing anything else.

- **`docs/PROGRESS.md` is updated on every phase change.** Never leave it stale. If an
  update is skipped, say so.
- **AI may append to `docs/PROGRESS.md`** (phase, readings, exercises, quiz, build notes,
  measurements, what clicked/confused, next action).
- **AI may amend `docs/LEARNING.md`** when reality diverges (gate unclear, slice needs
  splitting, source map wrong) and must note the change + reason in the progress log.
- **AI may amend `docs/DESIGN.md`** when a design decision changes, and appends a D-entry
  to its Decision log.
- **`AGENTS.md` rules change only on explicit user request.**
- Never mark a milestone `DONE` without passing its gate with evidence (tests/numbers).
- Keep `main` as the user's own implementation. Reference solutions go to the
  `references` branch; scratch exercise answers stay in `scratch/` (gitignored).

## Vertical slice map

Each milestone is a thin slice through every layer, not "theory for a month first".

| # | Slice | End state | Gate |
|---|-------|-----------|------|
| M0 | Scaffold + GGUF parse | CLI prints metadata and tensor directory for the Qwen2.5 model | Correct shapes/quant types match expected Qwen2.5-Coder-1.5B layout |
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
- GGUF spec (ggml-org/ggml docs), Qwen2.5 config/model card, Karpathy "Let's build GPT"
  and `llm.c`, Vulkan compute tutorials, Khronos Vulkan spec, Slang docs.
