//! One pinned local reviewer; isolated task session, no memory/tool adapter.
use super::*;
use crate::runtime_pool::RuntimePool;
use std::path::Path;
pub struct NativeReviewer<'a> {
    pub root: &'a Path,
    pub runtime: &'a RuntimePool,
    pub pins: &'a crate::model_pins::ModelPins,
    pub contract: &'a ReviewContract,
    pub scope: &'a str,
}
impl NativeReviewer<'_> {
    fn session(&self, revision: u64) -> String {
        crate::context::session_key(
            self.scope,
            "reasoning_acceptance",
            &self.contract.reviewer.sha256,
            revision,
        )
    }
    async fn preflight(&self) -> Result<()> {
        self.pins
            .verify_candidate(self.root, &self.contract.reviewer)
            .await
    }
}
#[async_trait]
impl ReviewerPort for NativeReviewer<'_> {
    async fn verify(&self) -> Result<()> {
        self.preflight().await
    }
    async fn complete(&self, packet: &Value, revision: u64, cancel: &AtomicBool) -> Result<Reply> {
        self.verify().await?;
        ensure!(
            !cancel.load(Ordering::Relaxed),
            "review cancelled before native inference"
        );
        let reply = self
            .runtime
            .complete_scoped(
                &self.contract.reviewer.model,
                &instruction(),
                &packet.to_string(),
                1024,
                cancel,
                &self.session(revision),
            )
            .await?;
        Ok(reply)
    }
    async fn cancel(&self, revision: u64) {
        self.runtime.stop_session(&self.session(revision)).await;
    }
}
