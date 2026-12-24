//! Backend boundary: buffers, matvec, and kernels go through a backend.
//!
//! CPU is the reference backend (M0-M5). Vulkan (`ash` + `vk-mem`, kernels in
//! Slang) arrives at M6.

pub mod cpu;
pub mod vulkan;
