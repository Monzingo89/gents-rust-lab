//! Paged CSV/XLSX documents, using confined bytes and copy-on-write outputs.
use crate::{
    contracts::{EmbeddedContracts, ToolContracts},
    service::document_worker,
    Tool, ToolContext,
};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
pub struct TableDocument;
impl Tool for TableDocument {
    fn runtime_requirements(&self) -> crate::RuntimeRequirements {
        crate::RuntimeRequirements {
            call_timeout_seconds: 30,
            ..Default::default()
        }
    }
    fn source(&self) -> &'static str {
        file!()
    }
    fn name(&self) -> &'static str {
        "table_document"
    }
    fn description(&self) -> &'static str {
        "Read paged CSV/XLSX rows or create a derived data table with explicit update_rows/delete_rows operations. Preserve duplicates, literal text and original source bytes. Mutations require a complete expected source SHA-256 and publish a NEW output file; no in-place overwrite. No formulas execute, macros, cloud calls or model inference. Separate table_document:read/create/update_rows/delete_rows grants apply."
    }
    fn schema(&self) -> Value {
        EmbeddedContracts.input_schema(self.name()).unwrap()
    }
    fn read_only(&self) -> bool {
        false
    }
    fn result_schema(&self, _arguments: Option<&Value>) -> Option<Value> {
        Some(
            json!({"type":"object","required":["columns","source_path","source_sha256","model_calls","provider_cost_usd"],"properties":{
                "columns":{"type":"array","items":{"type":"string"}},
                "rows":{"type":"array","maxItems":64,"items":{"type":"object"}},
                "source_path":{"oneOf":[{"type":"string"},{"type":"null"}]},
                "source_sha256":{"oneOf":[{"type":"string"},{"type":"null"}]},
                "model_calls":{"const":0},"provider_cost_usd":{"const":0},
                "total_rows":{"type":"integer","minimum":0,"maximum":10000},
                "offset":{"type":"integer","minimum":0},
                "next_offset":{"oneOf":[{"type":"integer"},{"type":"null"}]},
                "artifact":{"type":"object"}
            }}),
        )
    }
    fn read_only_call(&self, args: &Value) -> bool {
        args["op"] == "read"
    }
    fn external_effects(&self) -> bool {
        true
    }
    fn file_input_fields(&self) -> &'static [&'static str] {
        &["path"]
    }
    fn file_output_fields(&self) -> &'static [&'static str] {
        &["output"]
    }
    fn execute(&self, context: &ToolContext<'_>, args: Value) -> Result<Value> {
        EmbeddedContracts.validate(self.name(), &args)?;
        let op = args["op"].as_str().context("table operation required")?;
        let path = args.get("path").and_then(Value::as_str);
        let output = args.get("output").and_then(Value::as_str);
        if op != "read" {
            ensure!(output.is_some(), "new output path required");
        }
        let directory =
            crate::workspace::open(&context.authority.workspace(context.scope)?, op != "read")?;
        let extension = document_worker::table_format;
        let mut request = args.clone();
        let map = request
            .as_object_mut()
            .context("table arguments must be an object")?;
        map.remove("path");
        map.remove("output");
        map.remove("expected_sha256");
        let source_hash = if op != "create" {
            let path = path.context("source path required")?;
            let bytes = directory.read_bytes_complete(path, document_worker::LIMIT)?;
            let hash = crate::digest(&bytes);
            if op != "read" {
                ensure!(
                    args["expected_sha256"].as_str() == Some(hash.as_str()),
                    "complete source hash required; source changed or was not pinned"
                );
            }
            if let Some(expected) = args["expected_sha256"].as_str() {
                ensure!(
                    expected == hash,
                    "source hash changed; no table operation performed"
                );
            }
            map.insert("format".into(), json!(extension(path)?));
            map.insert("source_hex".into(), json!(document_worker::hex(&bytes)));
            Some(hash)
        } else {
            None
        };
        if let Some(output) = output {
            map.insert("output_format".into(), json!(extension(output)?));
            if op == "create" {
                map.insert("format".into(), json!(extension(output)?));
            }
        }
        let mut result = document_worker::transform(&request)?;
        if let Some(encoded) = result
            .as_object_mut()
            .context("invalid document result")?
            .remove("output_hex")
        {
            let bytes =
                document_worker::unhex(encoded.as_str().context("invalid document output")?)?;
            result["artifact"] =
                directory.create_bytes(output.context("document output required")?, &bytes)?;
        }
        result["source_path"] = json!(path);
        result["source_sha256"] = json!(source_hash);
        result["untrusted_content"] = json!(true);
        result["model_calls"] = json!(0);
        result["provider_cost_usd"] = json!(0);
        ensure!(
            result.to_string().len() <= 16000,
            "table packet exceeds tool budget; use fewer columns or a smaller page"
        );
        crate::safety::require_persistable(&result.to_string())?;
        Ok(result)
    }
}
