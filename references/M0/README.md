# M0 reference — GGUF reader

Minimal, tested reader for header, metadata KV, and tensor directory. Visible from the
start (option B): read it, understand it, rewrite your own in `crates/` — no copy-paste.

```
rustc --edition 2024 -O references/M0/gguf_ref.rs -o /tmp/gguf_ref
/tmp/gguf_ref models/qwen2.5-coder-1.5b-instruct-q8_0.gguf
rustc --edition 2024 --test references/M0/gguf_ref.rs -o /tmp/gguf_ref_test && /tmp/gguf_ref_test
```

Expected output: `references/M0/expected-output.txt` (339 tensors, 26 metadata entries,
data_offset 5950528).

| Piece | Does |
|-------|------|
| `Reader<R>` | Position-tracking little-endian reads + skip, errors carry byte offset |
| `parse_value` | GGUF KV type tag 0-12 dispatch; arrays summarize and skip elements |
| `parse_gguf` | Header -> metadata -> tensor infos -> alignment -> data offset |
| `type_name` / `value_type_name` | GGUF enum -> names for display |
| `print_summary` | Metadata + tensor table (shape printed row-major, dims reversed) |
