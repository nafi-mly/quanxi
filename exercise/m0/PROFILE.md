# M0 Diagnostic

Answer these in your own words. The agent will read them and set your reading path.

1. Have you written Rust beyond Rustlings? Which chapters?
2. Have you written a GPU kernel before? CUDA, Slang, or HLSL?
3. What is a subgroup? What is shared memory?
4. What does Q8_0 store per block?
5. What is a GGUF tensor table?

## Learner profile

- Rust: beginner; little practice beyond Rustlings, needs repetition until syntax is automatic.
- GPU: understands the CUDA conceptual model at a high level; has not written a serious kernel yet.
- Subgroups and shared memory: intuitive SIMT model present, terminology needs tightening.
- Q8_0: guessed one byte per weight plus a scale; initial block layout and symmetric quantization need correction.
- GGUF: understands relative offsets vaguely; needs the tensor table format.

Current level: beginner Rust, conceptual GPU only, GGUF/Q8_0 foundations needed

Reading path:
1. Rust Book plus Rustlings: ownership, structs, enums, traits, error handling, then small exercises.
2. Vulkan compute and Slang basics: buffers, descriptors, push constants, subgroups, shared memory, barriers.
3. GGUF format and Q8_0 block layout: header, metadata, tensor table, 32 int8 weights plus one fp16 scale per block.
