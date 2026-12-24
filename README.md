# quanxi

An inference engine for local LLMs, built learning-first.

The shape follows [uzu](https://github.com/trymirai/uzu): a Rust workspace with an
engine crate and a CLI app, a pluggable backend boundary (CPU first, Vulkan later),
GGUF model loading, KV cache, sampling, and GPU kernels written in Slang.

Target: run `qwen2.5-coder-1.5b-instruct-q8_0.gguf` end to end on modest hardware
(Ryzen 3 4300U + Radeon Renoir iGPU/RADV), then optimize CPU kernels and add a Vulkan
compute backend.

## Roadmap

1. GGUF header, metadata and tensor-directory parsing
2. Q8_0 block dequantization + scalar CPU forward pass (Qwen2)
3. Tokenizer, KV cache, sampling — end-to-end text generation
4. AVX2 + rayon, quantized matvec, measured tokens/sec and GB/s
5. Vulkan compute backend: raw `ash` + `vk-mem`, kernels in Slang compiled at build time

Design: [`docs/DESIGN.md`](docs/DESIGN.md) · Method & milestones:
[`docs/LEARNING.md`](docs/LEARNING.md).

## Build

```
cargo build
cargo run -p quanxi-cli -- --help
cargo test
```

Models are not committed; place GGUF files under `models/` (gitignored).

## Branches

- `main` — verified, demoable slices only (what you are looking at)
- `dev` — current development, experiments, and `docs/PROGRESS.md` state
- `references` — tested reference implementations per milestone
- `exercises` — drill exercises and answers per milestone

See [`docs/LEARNING.md`](docs/LEARNING.md) for how the branches move.

## License

MIT
