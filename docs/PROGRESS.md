# Progress

Update this file on **every phase change** (see `docs/LEARNING.md` -> Maintaining these
docs). New sessions start here.

## Current

- **Milestone:** M0 — Scaffold + GGUF parse
- **Phase:** READING + EXERCISES
- **Next action:** read assigned sections + web specs, do `exercises/M0/` in `scratch/M0/`,
  then return for QUIZ.

## Milestones

| # | Slice | Status |
|---|-------|--------|
| M0 | Scaffold + GGUF parse | in progress (READING + EXERCISES) |
| M1 | Quant blocks + dequant | pending |
| M2 | Tokenizer | pending |
| M3 | One-token forward | pending |
| M4 | KV cache + sampling | pending |
| M5 | CPU perf | pending |
| M6 | Vulkan backend | pending |

## Log

### M0 — Scaffold + GGUF parse
- [x] Repo scaffolded, docs written (`AGENTS.md`, `docs/DESIGN.md`, `docs/LEARNING.md`)
- [x] GRILL: pipeline order known (magic -> KV metadata -> tensor info -> aligned weights);
  rol/row-major index idea; alignment purpose intuitively right (hardware access chunks).
  Gaps: exact header fields, KV value types/encoding, tensor info fields/order, alignment
  computation, Q8_0 block layout, config extraction, tokenizer key names, loader failure
  behavior.
- [ ] READING: GGUF spec (ggml-org/ggml docs/gguf.md) + `llama.cpp/ggml/include/gguf.h`
  top comment/structs + `ggml/src/gguf.cpp` parsing (`gguf_init_from_file_ptr` at :966)
  + `gguf-py/gguf/constants.py` (types/keys) + `ggml/src/ggml-common.h` around :251
  (Q8_0 block, for M1 preview) + Qwen2.5-Coder-1.5B GGUF metadata keys via gguf-py.
- [ ] EXERCISES: `exercises/M0/` (LE byte reads, GGUF string decoding, KV type dispatch)
- [ ] QUIZ:
- [ ] BUILD:
- [ ] VERIFY:
- [ ] WRITE-UP:
- [ ] DONE

### M1 — Quant blocks + dequant
(waiting)

### M2 — Tokenizer
(waiting)

### M3 — One-token forward
(waiting)

### M4 — KV cache + sampling
(waiting)

### M5 — CPU perf
(waiting)

### M6 — Vulkan backend
(waiting)
