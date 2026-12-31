//! Rust core for 小水滴·个人版 (WaterWidget personal edition).
//!
//! Stage 1 migrates the pure cryptographic/protocol signing logic that used to
//! live in `OctSignature.kt`, `ProtocolSign.kt` and `Signer.java`.

pub mod crypto;
pub mod jni_bridge;
pub mod mission;
pub mod oct;
pub mod protocol;
pub mod signer;
