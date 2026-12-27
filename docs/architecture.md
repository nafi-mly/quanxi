# Architecture

## Shape
Workspace: `quanxi-engine` (library) and `quanxi-cli` (binary `qx`).

## Backend abstraction
`Backend` is a static witness trait. Associated types: `Context`, `Buffer`, `Pipeline`, `Kernels`.
`Context` owns device state and factories.
`Kernels` groups one trait per operation (matmul, rmsnorm, rope, attention, softmax, embedding).

## Kernel layout
`backends/vulkan/kernel/<op>/<op>.slang`.
Shared includes in `kernel/common/`.
One entry point per kernel file.

## Build pipeline
`build.rs`:
1. Locate `slangc`.
2. Compile every `.slang` to SPIR-V with `-reflection-json`.
3. Parse reflection for push-constant size and binding count.
4. Emit Rust constants into `OUT_DIR`.
5. Hash SPIR-V with `blake3`. Key `VkPipelineCache` by hash.

## Data flow
GGUF → mapped buffer → tensor offsets → kernels → logits → sampler.
No copy from file to device. One host-visible buffer for weights.

## Dependency rules
- `backends/common` defines traits. It imports nothing backend-specific.
- `backends/vulkan` implements traits. It may import `common`.
- `backends/cpu` implements traits for tests.
- `model` imports `common` only.
- `runtime` imports `common` only. It receives a generic `B: Backend`.
