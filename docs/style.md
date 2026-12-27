# Style

- `cargo fmt` is law.
- `cargo clippy -- -D warnings` is law.
- No `unsafe` without a comment explaining the invariant.
- No `unwrap()` in library code. Use `?` or explicit error.
- One module per file. Module name matches file name.
- Public items have doc comments.
- Kernel `.slang` files: one entry point, `main`, with `[shader("compute")]`.
- Push constants are a single struct. No individual uniform declarations.
- Buffer bindings are numbered sequentially per set.
- No magic numbers. Named constants live in `backends/common/gpu_types/`.
- Generated code is never edited by hand. Edit the generator.
