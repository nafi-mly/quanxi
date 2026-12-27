# Milestones

## M0 — Diagnostic
No code. Agent asks learner about Rust, Slang, Vulkan, GGUF.
Writes `exercise/PROFILE.md` with level and reading path.

## M1 — GGUF parser and CPU reference
Parse header, metadata, tensor table. Scalar Q8_0 matvec in Rust.
Acceptance: dump tensor names for Qwen2.5-Coder-1.5B; CPU matvec matches reference within `1e-3`.

## M2 — Vulkan beachhead
Context, UMA buffer, pipeline creation. `gemv_q8_0.slang`.
Acceptance: GPU matvec matches CPU reference within `1e-3`.

## M3 — Forward pass
RMSNorm, RoPE, SiLU-mul, softmax, decode attention, embedding.
Acceptance: one token through 28 layers matches reference logits within `1e-2`.

## M4 — End-to-end
`qx <model.gguf>` generates text.
Acceptance: coherent 20-token continuation.

## M5 — Speed
Repack Q8_0, vectorized loads, optional dp4a, pipeline cache.
Acceptance: measured tokens/s on the target machine, recorded in `docs/hardware.md`.
