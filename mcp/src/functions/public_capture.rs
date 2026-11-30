//! Tool contracts for the existing detached dispatcher and scoped capture store.
use crate::{
    contracts::{EmbeddedContracts, ToolContracts},
    repository::Engine,
    Tool, ToolContext,
};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};

pub struct PublicSource(pub &'static str);
impl Tool for PublicSource {
    fn source(&self) -> &'static str {
        file!()
    }
    fn name(&self) -> &'static str {
        self.0
    }
    fn description(&self) -> &'static str {
        if self.0 == "public_media" {
            "Acquire actual anonymous public captions into NEW timestamped transcript JSON, or download one complete bounded MP4/WebM representation into a NEW file. Discover HTML5 tracks/sources or available public YouTube player metadata. No credentials, account access, signature/challenge bypass, model calls, cloud fallback, overwrite or inferred missing timestamps. Separate captions/download grants; source provenance is not transcript accuracy or item identity."
        } else {
            "Capture an actual anonymous public HTTPS page or a decoded, played, sought and paused video frame into a NEW confined PNG. Pages include bounded image_candidates measured by the browser around capture; image_index can select an image_asset crop. These spatial leads do not verify atomic DOM/pixel identity, visibility or occlusion. Optional selector clicks are bounded. No credentials, accounts, cloud inference, generated pixels or identity approval. Installed macOS isolated browser required; unavailable/blocked sources are reported. Separate page/video grants."
        }
    }
    fn schema(&self) -> Value {
        EmbeddedContracts.input_schema(self.name()).unwrap()
    }
    fn read_only(&self) -> bool {
        false
    }
    fn external_effects(&self) -> bool {
        true
    }
    fn runtime_requirements(&self) -> crate::RuntimeRequirements {
        crate::RuntimeRequirements {
            installed_public_browser: true,
            call_timeout_seconds: if self.0 == "public_media" { 130 } else { 100 },
            ..Default::default()
        }
    }
    fn file_output_fields(&self) -> &'static [&'static str] {
        &["output"]
    }
    fn execute(&self, _: &ToolContext<'_>, _: Value) -> Result<Value> {
        anyhow::bail!("public source tools require the native detached dispatcher")
    }
}

pub struct CaptureRead(pub Engine);
impl Tool for CaptureRead {
    fn source(&self) -> &'static str {
        file!()
    }
    fn name(&self) -> &'static str {
        "capture_read"
    }
    fn description(&self) -> &'static str {
        "Read bounded retained metadata for an actual current-epoch public source capture. Actor defaults to self; sharing requires current memory_from. Rechecks the canonical receipt and artifact hash. Sections summary/text/links/documents/image_candidates; offset is a character or entry offset, limit counts 128-character text blocks or array entries. Older captures may lack image candidates. Source hints and geometry are not task authority, occlusion or item identity proof."
    }
    fn schema(&self) -> Value {
        EmbeddedContracts.input_schema(self.name()).unwrap()
    }
    fn read_only(&self) -> bool {
        true
    }
    fn execute(&self, context: &ToolContext<'_>, args: Value) -> Result<Value> {
        EmbeddedContracts.validate(self.name(), &args)?;
        let actor = args["actor"].as_str().unwrap_or(&context.scope.actor);
        let id = args["capture_id"].as_str().context("capture ID required")?;
        let capture = crate::public_capture::retained(&self.0, context, actor, id)?;
        let metadata: Value = serde_json::from_str(&capture.metadata_json)?;
        let offset = args["offset"].as_u64().unwrap_or(0) as usize;
        let limit = args["limit"].as_u64().unwrap_or(8) as usize;
        let section = args["section"].as_str().unwrap_or("summary");
        let mut result = json!({"capture_id":id,"actor":actor,"metadata_sha256":capture.metadata_sha,
            "section":section,"offset":offset,"identity_verified":false,"source_provenance_verified":true,"untrusted_content":true});
        if section == "summary" {
            result["summary"] = serde_json::from_str(&capture.result_json)?;
        } else if section == "text" {
            let text = metadata["text"]
                .as_str()
                .unwrap_or("")
                .chars()
                .collect::<Vec<_>>();
            let count = limit * 128;
            result["total"] = json!(text.len());
            result["text"] = json!(text.iter().skip(offset).take(count).collect::<String>());
            result["next_offset"] =
                json!((offset.saturating_add(count) < text.len()).then_some(offset + count));
        } else {
            let entries = metadata[section]
                .as_array()
                .context("capture section unavailable")?;
            result["total"] = json!(entries.len());
            result["entries"] = json!(entries.iter().skip(offset).take(limit).collect::<Vec<_>>());
            result["next_offset"] =
                json!((offset.saturating_add(limit) < entries.len()).then_some(offset + limit));
        }
        ensure!(
            result.to_string().len() <= 14000,
            "capture metadata page exceeds packet budget; reduce limit"
        );
        crate::safety::require_persistable(&result.to_string())?;
        Ok(result)
    }
}
