//! Shared Rust primitives compiled once by gents-local-mcp and reused by the harness.
pub mod broker_sources;
pub mod identifiers;
pub mod integrity;

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
