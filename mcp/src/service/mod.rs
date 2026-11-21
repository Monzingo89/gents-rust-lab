//! Shared implementation owners. Stateful dependencies are passed explicitly;
//! pure value/encoding operations need no container or global mutable state.
pub mod audit;
pub(crate) mod detached;
pub mod failure;
pub mod integrity;
#[cfg(target_os = "macos")]
pub(crate) mod process_group;
pub mod process_output;
pub mod rpc;
pub mod verification;

/// Cached observations must expire when extracted implementation code changes.
/// Keeping the dependency list here prevents each verifier from omitting a
/// shared service during a future maintenance change.
pub(crate) fn implementation_identity() -> String {
    integrity::digest(
        concat!(
            include_str!("mod.rs"),
            include_str!("audit.rs"),
            include_str!("detached.rs"),
            include_str!("failure.rs"),
            include_str!("integrity.rs"),
            include_str!("rpc.rs"),
            include_str!("process_output.rs"),
            include_str!("process_group.rs"),
            include_str!("verification.rs")
        )
        .as_bytes(),
    )
}
