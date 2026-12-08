//! Native inventory checkpoint and export boundaries. No model selection here.
use crate::{
    contracts::{EmbeddedContracts, ToolContracts},
    repository::Engine,
    service::detached::{Description, DetachedCall},
    Tool, ToolContext,
};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};

pub struct ItemBatch(pub Engine);
pub struct ItemExport(pub Engine);

const CLAIM_DESCRIPTION: Description = Description {
    domain: "inventory claim",
    effect: "checkpoint lease",
    failure_reason: "inventory claim observation failed",
};

impl crate::Registry {
    /// Host-only loop-control evidence. Reuses normal native claim admission
    /// and target selection without acquiring a lease or creating a receipt.
    pub fn item_claim_preconditions(
        &self,
        authority: &dyn crate::authority::Authority,
        scope: &crate::Scope,
        arguments: &Value,
    ) -> Result<Value> {
        DetachedCall::new(
            self,
            authority,
            scope,
            "item_batch",
            arguments.clone(),
            CLAIM_DESCRIPTION,
        )
        .observe_preconditions(|context, args| {
            crate::item_research::claim_preconditions(context, &self.persistence, args)
        })
    }

    /// Refresh data only for the caller's already-held lease. Reuse claim
    /// admission, including exact owner contracts; do not acquire a new row.
    pub fn current_item_claim(
        &self,
        authority: &dyn crate::authority::Authority,
        scope: &crate::Scope,
        arguments: &Value,
    ) -> Result<Value> {
        DetachedCall::new(
            self,
            authority,
            scope,
            "item_batch",
            arguments.clone(),
            CLAIM_DESCRIPTION,
        )
        .observe_preconditions(|context, args| {
            crate::item_research::current_claim(context, &self.persistence, args)
        })
    }
}
fn finish(context: &ToolContext<'_>, name: &str, args: &Value, mut value: Value) -> Result<Value> {
    value["untrusted_content"] = json!(true);
    ensure!(
        value.to_string().len() <= 14000,
        "inventory response exceeds packet budget; inspect a smaller page"
    );
    crate::safety::require_persistable(&value.to_string())?;
    let receipt = crate::service::rpc::native_receipt(
        context.scope,
        name,
        &crate::digest(args.to_string().as_bytes()),
        &value,
        context.policy.revision,
        false,
    )?;
    crate::service::rpc::check_tool_frame(&json!({"value":value,"receipt":receipt}))?;
    Ok(value)
}
impl Tool for ItemBatch {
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
        "item_batch"
    }
    fn description(&self) -> &'static str {
        "Import an actual pinned CSV/XLSX into durable per-row checkpoints, preserving duplicates and string IDs. Claim one item sequentially; record candidate/unresolved/waiting_human observations, inspect, release, retry, pause/resume or cancel. The actor that claims must record or release its claim; passing its token does not transfer claim authority. Claims never execute tools. Resume the same claim after a process restart and inspect existing external-action receipts before replay. Creator/run/current-policy scope and explicit operation grants apply. All nonempty supplied attributes are required literal comparisons; candidates are never verified identity. Native image evidence is checked against canonical receipts and current bytes; a reported URL is not proven provenance."
    }
    fn schema(&self) -> Value {
        EmbeddedContracts.input_schema(self.name()).unwrap()
    }
    fn read_only(&self) -> bool {
        false
    }
    fn read_only_call(&self, args: &Value) -> bool {
        matches!(args["op"].as_str(), Some("inspect" | "history"))
    }
    fn file_input_fields(&self) -> &'static [&'static str] {
        &["path"]
    }
    fn execute(&self, context: &ToolContext<'_>, args: Value) -> Result<Value> {
        EmbeddedContracts.validate(self.name(), &args)?;
        let result = crate::item_research::execute(context, &self.0, &args)?;
        finish(context, self.name(), &args, result)
    }
}
impl Tool for ItemExport {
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
        "item_export"
    }
    fn description(&self) -> &'static str {
        "Export every inventory checkpoint to a NEW CSV/XLSX result file. Requires an existing batch created by item_batch in this same run; export does not import or claim inventory rows. Results join the intact source inventory by source hash, sheet and source_row. Includes clearly truncated input previews, literal attribute counts, notes and actual evidence references. Recheck source/receipt/file hashes and label stale evidence. No overwrite, formula execution, identity approval, inference or automatic permission."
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
    fn file_output_fields(&self) -> &'static [&'static str] {
        &["output"]
    }
    fn execute(&self, context: &ToolContext<'_>, args: Value) -> Result<Value> {
        EmbeddedContracts.validate(self.name(), &args)?;
        let batch = crate::item_research::load(context, &self.0, &args, true)?;
        let rows = crate::item_research::export_rows(context, &self.0, &batch)?;
        let output = args["output"].as_str().context("result output required")?;
        let format = crate::service::document_worker::table_format(output)?;
        let columns = [
            "source_path",
            "source_sha256",
            "sheet",
            "source_row",
            "item_id",
            "input_preview",
            "input_preview_truncated",
            "state",
            "note",
            "source_url_reported",
            "observation_accessible",
            "evidence_current",
            "equal_attributes",
            "different_attributes",
            "unobserved_attributes",
            "evidence_refs",
            "identity_verified",
        ];
        let mut encoded = crate::service::document_worker::transform(
            &json!({"op":"create","format":format,"columns":columns,"rows":rows}),
        )?;
        let hex = encoded
            .as_object_mut()
            .context("invalid result export")?
            .remove("output_hex")
            .context("missing result export bytes")?;
        let bytes = crate::service::document_worker::unhex(
            hex.as_str().context("invalid result export encoding")?,
        )?;
        let directory =
            crate::workspace::open(&context.authority.workspace(context.scope)?, false)?;
        let artifact = directory.create_bytes(output, &bytes)?;
        finish(
            context,
            self.name(),
            &args,
            json!({"batch":batch.id,"creator":batch.creator,"source_sha256":batch.sha256,"artifact":artifact,"total_rows":rows.len(),"notes":encoded["notes"],"identity_verified":false,"provider_cost_usd":0,"model_calls":0}),
        )
    }
}
