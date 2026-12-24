# Learning pipeline

How work proceeds in `quanxi`. Any session (human + AI) follows this so the project
stays consistent across days, tools, and AI assistants.

## The loop (per milestone)

```
GRILL  ->  PREREQS/READING  ->  STEP AWAY  ->  QUIZ  ->  BUILD  ->  VERIFY  ->  WRITE-UP  ->  DONE
```

1. **GRILL** — AI probes what you already know about the milestone's concepts
   (mental-model questions, shape tracing, "what happens if..."). Honest answers only;
   gaps are the point.
2. **PREREQS / READING** — based on gaps, AI assigns a short reading list:
   specific chapters/sections from the books below plus 1-2 web references, each with
   a one-line goal. Add it to `docs/PROGRESS.md`.
3. **STEP AWAY** — you read/think for minutes or days, no AI help needed. This is a
   normal, expected phase.
4. **QUIZ** — AI asks closed-book questions on the reading before any code. Not a pass/fail
   grade; a failed quiz just means re-read the specific section or ask for a different
   explanation. Don't build until the basics are solid.
5. **BUILD** — you write the slice. AI reviews code, asks guiding questions, points at
   the exact failing line/concept. No full-solution dumps unless explicitly asked.
6. **VERIFY** — run tests and measure real numbers (logit parity, tokens/sec, bandwidth).
   Milestone-specific gate must pass.
7. **WRITE-UP** — short note in `docs/` (or `docs/journal/M<n>.md`) explaining in your own
   words what this slice does, how it works, and what was measured. This is the material
   for videos and blog posts later.
8. **DONE** — update `docs/PROGRESS.md`, commit, move to next slice.

## Vertical slice map

Each milestone is a thin slice through every layer, not "theory for a month first".

| # | Slice | End state | Gate |
|---|-------|-----------|------|
| M0 | Scaffold + GGUF parse | CLI prints metadata and tensor directory for the Qwen2.5 model | Correct shapes/quant types match expected Qwen2.5-Coder-1.5B layout |
| M1 | Quant blocks + dequant | Q8_0 blocks decode to f32 correctly | Dequantized values match reference/known checks within tolerance |
| M2 | Tokenizer | Text -> token ids -> text roundtrip from GGUF vocab/merges | Tokenization matches llama.cpp on fixed prompts |
| M3 | One-token forward | Prompt prompt -> logits; argmax matches reference | Greedy next-token argmax matches llama.cpp on 3 prompts |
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

Web/local references used along the way:
- `~/nafi-vault/1-projects/open-source/llama2.c` (`run.c`) — minimal forward pass.
- `~/nafi-vault/1-projects/open-source/llama.cpp` — GGUF reference + parity target.
- `~/nafi-vault/1-projects/open-source/uzu` — architecture reference (see `AGENTS.md`).
- GGUF spec (ggml-org/ggml docs), Qwen2.5 config/model card, Karpathy "Let's build GPT"
  and `llm.c`, Vulkan compute tutorials, Khronos Vulkan spec, Slang docs.

## AI protocol

At session start, AI must:
1. Read `AGENTS.md`, `docs/LEARNING.md`, `docs/PROGRESS.md`.
2. State the current phase and next action from `PROGRESS.md`.
3. Then follow the phase rules above, updating `PROGRESS.md` as phases complete.
