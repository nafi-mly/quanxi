# quanxi

An inference engine for local LLMs, built learning-first.

The shape follows [uzu](https://github.com/trymirai/uzu): a Rust workspace with an
engine crate and a CLI app, a pluggable backend boundary (CPU first, Vulkan later),
GGUF model loading, KV cache, sampling, and GPU kernels written in Slang.

Target: run `qwen2.5-coder-1.5b-instruct-q8_0.gguf` end to end on a Ryzen 3 4300U
with Radeon Renoir (RADV), then optimize CPU kernels and add a Vulkan compute backend.

## Status

M0 scaffold. See `docs/PROGRESS.md` for the current milestone and `docs/LEARNING.md`
for the learning pipeline.

## Build

```
cargo build
cargo run -p quanxi-cli -- --help
cargo test
```

## License

MIT
