# M0 exercises — GGUF parsing muscle memory

Do these after the readings, during the step-away phase. Copy each file into
`scratch/M0/`, implement the `todo!()`s yourself, and run the built-in tests:

```
mkdir -p scratch/M0
cp exercises/M0/*.rs scratch/M0/
cd scratch/M0
rustc --test e1_read_le.rs -o e1 && ./e1
rustc --test e2_gguf_string.rs -o e2 && ./e2
rustc --test e3_kv_value.rs -o e3 && ./e3
```

Rules: no AI help on the implementations until you have tried; bring back failing
output or questions. `Result<_, String>` is fine here — errors should say what was
wrong (offset/bytes needed vs got).

1. **e1_read_le.rs** — bounds-checked little-endian reads (`u32`, `u64`) from `&[u8]`.
2. **e2_gguf_string.rs** — GGUF string: `u64` LE length, then that many UTF-8 bytes;
   advance the offset cursor.
3. **e3_kv_value.rs** — GGUF scalar/string KV value dispatch by `gguf_type` tag
   (see `llama.cpp/ggml/include/gguf.h` enum, and `gguf-py/gguf/constants.py`), unknown
   tag -> `Err`.

Run the tests; they should all pass when done. Bring back any questions/errors.
