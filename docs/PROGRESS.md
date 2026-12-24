# Progress

Update this file on **every phase change** (see `docs/LEARNING.md` -> Maintaining these
docs). New sessions start here.

## Current

- **Milestone:** M0 — GGUF parse
- **Phase:** GRILL (reference + expected output ready to run)
- **Next action:** run the M0 reference, look at expected output, then answer the 4-6
  diagnosis (GRILL) questions; then reading + fill-in exercises.
- **Branches:** `main` (clean public product), `dev` (live state + development; this
  file lives only here), `references` (`references/M0/`), `exercises` (`exercises/M0/`
  specs + your answers in `solutions/`).

## Milestones

| # | Slice | Status |
|---|-------|--------|
| M0 | GGUF parse | in progress (GRILL) |
| M1 | Quant blocks + dequant | pending |
| M2 | Tokenizer | pending |
| M3 | One-token forward | pending |
| M4 | KV cache + sampling | pending |
| M5 | CPU perf | pending |
| M6 | Vulkan backend | pending |

## Log

### M0 — GGUF parse
- [x] Repo scaffolded, docs written (`AGENTS.md`, `docs/DESIGN.md`, `docs/LEARNING.md`)
- [x] Branch cleanup: `main` slimmed to public product (README onboarding, no
  `PROGRESS.md`/exercises); `dev` holds this live state; `references`/`exercises`
  rebuilt on top of clean `main` with only their folders.
- [x] REFERENCE: `references/M0/gguf_ref.rs` + `README.md` + `expected-output.txt` on
  `references` branch (`references/M0/`); 4 unit tests pass; parsed real model: 339
  tensors, 26 metadata entries, data_offset 5950528, Q8_0 weights, F32 norms/biases.
- [x] RUN/EXPECT shown to user (command + expected output path).
- [ ] GRILL: earlier pre-reference answers kept as rough baseline; now diagnose against
  the running reference.
- [ ] READING:
- [ ] EXERCISES: old generic templates in `exercises/M0/` to be replaced by
  fill-in-the-blank puzzles derived from `references/M0/gguf_ref.rs` after GRILL.
  Answers go on `exercises` branch (`exercises/M0/solutions/`).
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
