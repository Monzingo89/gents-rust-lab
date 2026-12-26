//! Shared implementation owners. Stateful dependencies are passed explicitly;
//! pure value/encoding operations need no container or global mutable state.
pub mod audit;
pub(crate) mod detached;
pub mod document_worker;
pub mod failure;
pub mod inference_allowance;
pub mod inference_progress;
pub use crate::helpers::integrity;
#[cfg(unix)]
pub mod media_lease;
#[cfg(target_os = "macos")]
pub(crate) mod process_group;
pub mod process_output;
pub mod rpc;
pub mod verification;

#[cfg(target_os = "macos")]
pub(crate) fn support_root() -> anyhow::Result<std::path::PathBuf> {
    if let Some(path) = std::env::var_os("GENTS_SUPPORT_ROOT") {
        return Ok(std::path::PathBuf::from(path).canonicalize()?);
    }
    let current = std::env::current_dir()?;
    for path in current.ancestors().take(3) {
        if path.join("mcp/Cargo.toml").is_file() && path.join("Cargo.toml").is_file() {
            return Ok(path.canonicalize()?);
        }
    }
    anyhow::bail!(
        "local support missing; run from the monorepo root or configure host GENTS_SUPPORT_ROOT"
    )
}

/// Cached observations must expire when extracted implementation code changes.
/// Keeping the dependency list here prevents each verifier from omitting a
/// shared service during a future maintenance change.
pub(crate) fn implementation_identity() -> String {
    let source = concat!(
        include_str!("mod.rs"),
        include_str!("../lib.rs"),
        include_str!("audit.rs"),
        include_str!("document_worker.rs"),
        include_str!("../workspace.rs"),
        include_str!("../workspace_path.rs"),
        include_str!("../owner_inputs.rs"),
        include_str!("../vision_profiles.rs"),
        include_str!("../../../config/vision.local.json"),
        include_str!("../../documents/worker.py"),
        include_str!("../../documents/image_worker.py"),
        include_str!("../item_research/mod.rs"),
        include_str!("../functions/transcript_match.rs"),
        include_str!("../transcript.rs"),
        include_str!("../transcription.rs"),
        include_str!("../transcription/lineage.rs"),
        include_str!("../functions/transcription.rs"),
        include_str!("../../media/transcribe.py"),
        include_str!("../../../config/transcription.local.json"),
        include_str!("../public_capture.rs"),
        include_str!("../registry_public_capture.rs"),
        include_str!("../functions/public_capture.rs"),
        include_str!("../../../scripts/research-browser.mjs"),
        include_str!("../../../scripts/public-media.mjs"),
        include_str!("../../../scripts/browser-public-http.mjs"),
        include_str!("../../../scripts/public-network.mjs"),
        include_str!("../angular_check/browser_profile.mjs"),
        include_str!("detached.rs"),
        include_str!("failure.rs"),
        include_str!("../../../helpers/mod.rs"),
        include_str!("../../../helpers/broker_sources.rs"),
        include_str!("../../../helpers/integrity.rs"),
        include_str!("../../../helpers/identifiers.rs"),
        include_str!("inference_allowance.rs"),
        include_str!("inference_progress.rs"),
        include_str!("media_lease.rs"),
        include_str!("rpc.rs"),
        include_str!("process_output.rs"),
        include_str!("process_group.rs"),
        include_str!("verification.rs")
    );
    let mut source = source.to_owned();
    for (_, implementation) in crate::helpers::broker_sources::SOURCES {
        source.push_str(implementation);
    }
    integrity::digest(
        format!("{source}{}", crate::repository::implementation_identity()).as_bytes(),
    )
}
