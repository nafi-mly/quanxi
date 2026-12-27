# Next (post-v1)

- Correctness: tokenizer parity, chat template, streaming, sampling.
- Speed: dp4a, prefill GEMM tiling, async dispatch, pipeline cache persistence.
- Models: Qwen2.5 variants, Llama 3, Gemma.
- Quant: Q4_K, Q6_K, F16.
- Features: speculative decoding, KV quantization, batching, grammar.
- Platform: other Vulkan GPUs, Windows, CPU SIMD fallback.

Nothing here enters v1 acceptance. v1 is Qwen2.5-Coder-1.5B Q8_0 on Vulkan/RADV via `qx <model>`.
