//! quanxi-engine: inference engine for local LLMs.
//!
//! Phase-0 layout mirrors uzu's engine boundary: model code calls into a
//! pluggable backend (CPU first, Vulkan later). See `AGENTS.md` and
//! `docs/LEARNING.md` for the current milestone.

pub mod backends;
pub mod forward;
pub mod gguf;
pub mod kv_cache;
pub mod model;
pub mod sample;
pub mod tensor;
pub mod tokenizer;

/// Engine version, kept in sync with the workspace version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
