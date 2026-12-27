# Requirements

## Runtime
- Vulkan 1.4-capable device or CPU fallback.
- 64-wide subgroup or runtime query.
- 64 KB workgroup shared memory minimum.
- 8 GB system RAM recommended for Q8_0 1.5B.
- 3 GB free RAM during inference.

## Build
- Rust stable (edition 2024).
- `slangc` 2026.18 or newer.
- Vulkan SDK or system Vulkan headers.

## No personal fingerprints
`main` must pass on any machine meeting the list above.
`qx doctor` prints pass/fail. It does not print vendor names or device IDs.
