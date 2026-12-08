//! Deterministic local pixel operations, independent of visual-model selection.
use crate::{
    contracts::{EmbeddedContracts, ToolContracts},
    repository::{entities::PublicCapture, Engine},
    service::{
        detached::{Description, DetachedCall},
        document_worker,
    },
    Registry, Tool, ToolContext,
};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{cell::Cell, path::PathBuf};
pub struct ImageAsset;
const CROP_DESCRIPTION: Description = Description {
    domain: "Image crop",
    effect: "local pixel computation; workspace publication starts only after source and authority revalidation",
    failure_reason: "image_crop_not_committed",
};
impl Tool for ImageAsset {
    fn source(&self) -> &'static str {
        file!()
    }
    fn name(&self) -> &'static str {
        "image_asset"
    }
    fn description(&self) -> &'static str {
        "Inspect an actual confined PNG/JPEG/WebP or crop into a NEW metadata-stripped PNG. Crop a native page/frame using capture_id and optional source_actor for a currently shared capture; the native service resolves and revalidates its source path/hash. A page's image_index selects a retained observed rectangle instead of box. Otherwise provide path, complete expected_sha256 and box. Select one source and rectangle form only. Returns actual dimensions, hashes and rectangle. Geometry is not visibility, occlusion or item identity verification. No generation, inference, arbitrary paths, network or overwrite. Separate inspect/crop grants."
    }
    fn schema(&self) -> Value {
        EmbeddedContracts.input_schema(self.name()).unwrap()
    }
    fn read_only(&self) -> bool {
        false
    }
    fn read_only_call(&self, args: &Value) -> bool {
        args["op"] == "inspect"
    }
    fn external_effects(&self) -> bool {
        true
    }
    fn runtime_requirements(&self) -> crate::RuntimeRequirements {
        crate::RuntimeRequirements {
            call_timeout_seconds: 30,
            ..Default::default()
        }
    }
    fn file_input_fields(&self) -> &'static [&'static str] {
        &["path"]
    }
    fn file_output_fields(&self) -> &'static [&'static str] {
        &["output"]
    }
    fn execute(&self, context: &ToolContext<'_>, args: Value) -> Result<Value> {
        let engine = Engine::default();
        let prepared = prepare(&engine, context, &args)?;
        let result = document_worker::transform_image(&prepared.request)?;
        finish(
            &engine,
            context,
            &args,
            &prepared,
            result,
            &Cell::new(false),
        )
    }
}

struct Prepared {
    root: PathBuf,
    path: String,
    source_hash: String,
    capture: Option<PublicCapture>,
    request: Value,
}

fn prepare(engine: &Engine, context: &ToolContext<'_>, args: &Value) -> Result<Prepared> {
    EmbeddedContracts.validate("image_asset", args)?;
    let capture = args["capture_id"]
        .as_str()
        .map(|id| {
            let actor = args["source_actor"]
                .as_str()
                .unwrap_or(&context.scope.actor);
            let capture = crate::public_capture::retained(engine, context, actor, id)?;
            let published: Value = serde_json::from_str(&capture.result_json)?;
            ensure!(
                capture.tool == "public_capture"
                    && matches!(
                        published["kind"].as_str(),
                        Some("page_screenshot" | "video_frame")
                    ),
                "capture reference must identify a native page screenshot or video frame"
            );
            Ok::<_, anyhow::Error>(capture)
        })
        .transpose()?;
    let path = capture
        .as_ref()
        .map(|capture| capture.path.as_str())
        .or_else(|| args["path"].as_str())
        .context("image input required")?;
    let expected = capture
        .as_ref()
        .map(|capture| capture.sha256.as_str())
        .or_else(|| args["expected_sha256"].as_str());
    let root = context.authority.workspace(context.scope)?;
    let directory = crate::workspace::open(&root, false)?;
    let bytes = directory.read_bytes_complete(path, document_worker::LIMIT)?;
    let source_hash = crate::digest(&bytes);
    let op = args["op"].as_str().context("image operation required")?;
    if op == "crop" {
        ensure!(
            expected == Some(source_hash.as_str()),
            "source SHA-256 does not match expected_sha256; no crop performed"
        );
        let output = args["output"].as_str().context("crop output required")?;
        ensure!(
            std::path::Path::new(output)
                .extension()
                .and_then(|s| s.to_str())
                == Some("png"),
            "crop output must be a new PNG"
        );
        crate::owner_inputs::require_new_destination(context, output, document_worker::LIMIT)?;
    }
    if let Some(expected) = expected {
        ensure!(expected == source_hash, "image source hash changed");
    }
    let mut request = json!({"op":op,"source_hex":document_worker::hex(&bytes)});
    if op == "crop" {
        request["box"] = if let Some(index) = args["image_index"].as_u64() {
            let capture = capture
                .as_ref()
                .context("image index requires a native capture")?;
            let published: Value = serde_json::from_str(&capture.result_json)?;
            let metadata: Value = serde_json::from_str(&capture.metadata_json)?;
            let regions = crate::public_capture::image_regions(
                &metadata,
                published["width"]
                    .as_u64()
                    .context("image region source width missing")?,
                published["height"]
                    .as_u64()
                    .context("image region source height missing")?,
            )?;
            regions
                .get(index as usize)
                .context("image region index unavailable in this capture")?["box"]
                .clone()
        } else {
            args["box"].clone()
        };
    }
    Ok(Prepared {
        root,
        path: path.to_owned(),
        source_hash,
        capture,
        request,
    })
}

fn finish(
    engine: &Engine,
    context: &ToolContext<'_>,
    args: &Value,
    prepared: &Prepared,
    mut result: Value,
    publication_started: &Cell<bool>,
) -> Result<Value> {
    let output = result
        .as_object_mut()
        .context("invalid image result")?
        .remove("output_hex");
    if args["op"] == "crop" {
        let encoded = output.context("crop worker returned no pixels")?;
        let output_bytes =
            document_worker::unhex(encoded.as_str().context("invalid image output")?)?;
        let destination = args["output"].as_str().context("crop output required")?;
        ensure!(
            context.authority.workspace(context.scope)? == prepared.root,
            "image workspace changed; no crop performed"
        );
        if let Some(capture) = &prepared.capture {
            let current =
                crate::public_capture::retained(engine, context, &capture.actor, &capture.id)?;
            ensure!(
                current == *capture,
                "capture reference changed; no crop performed"
            );
        }
        let directory = crate::workspace::open(&prepared.root, false)?;
        let current = directory.read_bytes_complete(&prepared.path, document_worker::LIMIT)?;
        ensure!(
            crate::digest(&current) == prepared.source_hash,
            "source hash changed; no crop performed"
        );
        crate::owner_inputs::require_new_destination(context, destination, document_worker::LIMIT)?;
        publication_started.set(true);
        result["artifact"] = directory.create_bytes(destination, &output_bytes)?;
    } else {
        ensure!(
            output.is_none(),
            "inspect worker unexpectedly returned output pixels"
        );
    }
    result["source_path"] = json!(prepared.path);
    result["source_sha256"] = json!(prepared.source_hash);
    if let Some(capture) = &prepared.capture {
        result["source_capture"] = json!({"actor":capture.actor,"capture_id":capture.id,"result_sha256":capture.result_sha});
    }
    if let Some(index) = args["image_index"].as_u64() {
        result["source_image_index"] = json!(index);
    }
    Ok(result)
}

impl Registry {
    /// Check the exact proposed crop's current native preparation conditions.
    /// This is host metadata, not a tool result, approval or reusable prepared
    /// call. No pixels are decoded/transformed/published or returned here.
    pub fn image_crop_preconditions(
        &self,
        authority: &dyn crate::authority::Authority,
        scope: &crate::Scope,
        arguments: &Value,
    ) -> Result<Value> {
        ensure!(
            arguments["op"] == "crop",
            "crop observation requires crop arguments"
        );
        DetachedCall::new(self, authority, scope, "image_asset", arguments.clone(), CROP_DESCRIPTION)
            .observe_preconditions(|context, args| {
                let prepared = prepare(&self.persistence, context, args)?;
                Ok(json!({"tool":"image_asset","operation":"crop","actor":scope.actor,"phase":scope.phase,
                    "arguments_sha256":crate::digest(args.to_string().as_bytes()),
                    "policy_revision":context.policy.revision,"observed_at_ms":crate::now_ms(),"passed":true,
                    "source":{"path":prepared.path,"sha256":prepared.source_hash},"new_destination":args["output"],
                    "authority_granted":false,"execution_established":false,
                    "scope":"Snapshot of current crop admission/preparation: current job/policy, confined source bytes matching the expected pin or canonical capture, and new destination. No image decoding, rectangle-bounds or identity check, transformation, publication, tool receipt or approval. Execution must repeat native checks; a later source, destination or policy change can reject it."}))
            })
    }
    pub(crate) fn call_image_crop(
        &self,
        authority: &dyn crate::authority::Authority,
        scope: &crate::Scope,
        arguments: Value,
    ) -> Result<Value> {
        let publication_started = Cell::new(false);
        DetachedCall::new(
            self,
            authority,
            scope,
            "image_asset",
            arguments,
            CROP_DESCRIPTION,
        )
        .with_publication_boundary(&publication_started)
        .execute(
            |context, args| prepare(&self.persistence, context, args),
            |prepared| document_worker::transform_image(&prepared.request),
            |context, args, prepared, result| {
                finish(
                    &self.persistence,
                    context,
                    args,
                    prepared,
                    result,
                    &publication_started,
                )
            },
        )
    }
}
