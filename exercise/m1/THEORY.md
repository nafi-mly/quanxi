# M1 Theory: GGUF and Q8_0

Read the links, then answer the five questions in your own words before starting the puzzles. Keep answers short.

## Links

- GGUF specification: https://github.com/ggml-org/ggml/blob/master/docs/gguf.md
- Half-precision floating point format: https://en.wikipedia.org/wiki/Half-precision_floating-point_format
- Rust Book, ownership: https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
- Rust Book, enums and pattern matching: https://doc.rust-lang.org/book/ch06-00-enums.html
- Rust Book, error handling: https://doc.rust-lang.org/book/ch09-00-error-handling.html
- Rust standard library: https://doc.rust-lang.org/std/primitive.f32.html and https://doc.rust-lang.org/std/primitive.slice.html

## Questions

1. A Q8_0 block is 34 bytes. Which bytes hold the scale, how is that scale encoded, and how are the remaining 32 bytes interpreted? Why is there no zero point?
2. GGUF stores metadata and the tensor table before the payload. How do you find where the payload begins, and what are tensor offsets relative to?
3. What changes when `general.alignment` is present, and what value applies when it is absent?
4. Why must matvec columns be a nonzero multiple of 32, and how does each block map to input columns?
5. GGUF metadata values can have different types. How does a parser read a value without knowing the type in advance, and how are arrays handled?
