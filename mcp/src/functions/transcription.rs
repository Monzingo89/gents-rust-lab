use crate::{
    contracts::{EmbeddedContracts, ToolContracts},
    RuntimeRequirements, Tool, ToolContext,
};
use anyhow::Result;
use serde_json::Value;
pub struct Transcription(pub bool);
impl Tool for Transcription {
    fn name(&self) -> &'static str {
        if self.0 {
            "audio_transcribe"
        } else {
            "transcription_models"
        }
    }
    fn source(&self) -> &'static str {
        file!()
    }
    fn description(&self) -> &'static str {
        if self.0 {
            "Transcribe one pinned workspace audio/video window using a selected installed local model ID, owner-frozen model/profile ceiling and shared run-wide call allowance. Actual offline CPU ASR with estimated timestamps; generated text is unverified. NEW JSON only. No cloud, model download, overwrite, identity approval or invented captions."
        } else {
            "List installed transcription profile IDs, checkpoint pins, configured window/memory ceilings and profile digest. No model loading, downloads or execution permission. CEO chooses among owner-approved IDs."
        }
    }
    fn schema(&self) -> Value {
        EmbeddedContracts.input_schema(self.name()).unwrap()
    }
    fn read_only(&self) -> bool {
        !self.0
    }
    fn external_effects(&self) -> bool {
        self.0
    }
    fn file_input_fields(&self) -> &'static [&'static str] {
        if self.0 {
            &["path"]
        } else {
            &[]
        }
    }
    fn file_output_fields(&self) -> &'static [&'static str] {
        if self.0 {
            &["output"]
        } else {
            &[]
        }
    }
    fn runtime_requirements(&self) -> RuntimeRequirements {
        RuntimeRequirements {
            exclusive_local_model: self.0,
            call_timeout_seconds: if self.0 { 210 } else { 10 },
            ..Default::default()
        }
    }
    fn execute(&self, _: &ToolContext<'_>, args: Value) -> Result<Value> {
        EmbeddedContracts.validate(self.name(), &args)?;
        anyhow::ensure!(
            !self.0,
            "transcription requires the detached native dispatcher"
        );
        crate::transcription::models()
    }
}
