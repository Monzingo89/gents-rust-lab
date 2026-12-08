//! Anonymous source captures. No model calls, credentials or browser authority
//! from page text. Long browsing releases the shared SQLite writer lock.
use crate::{
    repository::{entities::PublicCapture, Engine},
    ToolContext,
};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::path::PathBuf;

pub fn install(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS mcp_public_captures_v1(run_id TEXT NOT NULL,actor TEXT NOT NULL,id TEXT NOT NULL,epoch INTEGER NOT NULL,tool TEXT NOT NULL DEFAULT 'public_capture',args_sha TEXT NOT NULL,result_sha TEXT NOT NULL,path TEXT NOT NULL,sha256 TEXT NOT NULL,metadata_json TEXT NOT NULL,metadata_sha TEXT NOT NULL,result_json TEXT NOT NULL,created INTEGER NOT NULL,PRIMARY KEY(run_id,actor,id));CREATE INDEX IF NOT EXISTS mcp_public_capture_path_v1 ON mcp_public_captures_v1(run_id,epoch,path,sha256);")?;
    let has_tool = |db: &Connection| -> Result<bool> {
        Ok(db.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('mcp_public_captures_v1') WHERE name='tool')",[],|row|row.get(0))?)
    };
    if !has_tool(db)? {
        let tx =
            rusqlite::Transaction::new_unchecked(db, rusqlite::TransactionBehavior::Immediate)?;
        if !has_tool(&tx)? {
            tx.execute_batch("ALTER TABLE mcp_public_captures_v1 ADD COLUMN tool TEXT NOT NULL DEFAULT 'public_capture'")?;
        }
        tx.commit()?;
    }
    Ok(())
}
fn public_url(value: &str) -> Result<()> {
    let url = reqwest::Url::parse(value).context("public HTTPS URL required")?;
    ensure!(
        url.scheme() == "https"
            && url.host_str().is_some()
            && url.port_or_known_default() == Some(443)
            && url.username().is_empty()
            && url.password().is_none(),
        "credential-free public HTTPS on port 443 required"
    );
    Ok(())
}
pub(crate) struct Prepared {
    root: PathBuf,
    #[cfg(target_os = "macos")]
    node: PathBuf,
    #[cfg(target_os = "macos")]
    browser: PathBuf,
    request: Value,
    output: String,
    pins: Vec<(PathBuf, String)>,
}

/// Spatial leads from the pinned browser controller. Bracketed geometry is
/// neither an atomic DOM/pixel observation nor item/occlusion verification.
pub(crate) fn image_regions(metadata: &Value, width: u64, height: u64) -> Result<&[Value]> {
    let geometry = &metadata["image_geometry"];
    ensure!(
        metadata["kind"] == "page_screenshot"
            && geometry["version"] == 1
            && geometry["coordinate_space"] == "screenshot_pixels"
            && geometry["method"] == "browser_box_model"
            && geometry["observations"] == "bracketed_not_atomic"
            && geometry["occlusion_checked"] == false
            && geometry["identity_verified"] == false
            && (1..=4096).contains(&width)
            && (1..=4096).contains(&height)
            && geometry["width"] == width
            && geometry["height"] == height,
        "image region geometry unavailable or inconsistent with captured pixels"
    );
    let regions = metadata["image_candidates"]
        .as_array()
        .context("image region metadata unavailable")?;
    ensure!(regions.len() <= 24, "image region count exceeds budget");
    for (index, region) in regions.iter().enumerate() {
        let rectangle = &region["box"];
        let coordinate = |key: &str| {
            rectangle[key]
                .as_u64()
                .context("invalid image region rectangle")
        };
        let (left, top, w, h) = (
            coordinate("left")?,
            coordinate("top")?,
            coordinate("width")?,
            coordinate("height")?,
        );
        ensure!(
            region["image_index"] == index
                && region["dom_index"]
                    .as_u64()
                    .is_some_and(|value| value < 128)
                && region["bounds_bracketed"] == true
                && rectangle
                    .as_object()
                    .is_some_and(|fields| fields.len() == 4)
                && w > 0
                && h > 0
                && left.checked_add(w).is_some_and(|end| end <= width)
                && top.checked_add(h).is_some_and(|end| end <= height),
            "image region rectangle or index does not bind captured pixels"
        );
    }
    Ok(regions)
}
#[cfg(target_os = "macos")]
fn pins(root: &std::path::Path) -> Result<Vec<(PathBuf, String)>> {
    use std::os::unix::fs::PermissionsExt;
    let sources: [(&str, &[u8]); 7] = [
        (
            "scripts/public-media.mjs",
            include_bytes!("../../scripts/public-media.mjs"),
        ),
        (
            "scripts/research-browser.mjs",
            include_bytes!("../../scripts/research-browser.mjs"),
        ),
        (
            "scripts/browser-public-http.mjs",
            include_bytes!("../../scripts/browser-public-http.mjs"),
        ),
        (
            "scripts/public-network.mjs",
            include_bytes!("../../scripts/public-network.mjs"),
        ),
        (
            "config/public-network-policy.json",
            include_bytes!("../../config/public-network-policy.json"),
        ),
        (
            "mcp/src/angular_check/browser_profile.mjs",
            include_bytes!("angular_check/browser_profile.mjs"),
        ),
        (
            "package-lock.json",
            include_bytes!("../../package-lock.json"),
        ),
    ];
    sources
        .into_iter()
        .map(|(relative, expected)| {
            let path = root.join(relative).canonicalize()?;
            let bytes = std::fs::read(&path)?;
            ensure!(
                bytes == expected,
                "public browser support differs from the current binary; rebuild before execution"
            );
            ensure!(
                path.metadata()?.permissions().mode() & 0o022 == 0,
                "public browser support must be owner controlled"
            );
            Ok((path, crate::digest(&bytes)))
        })
        .collect()
}
fn check_pins(prepared: &Prepared) -> Result<()> {
    for (path, expected) in &prepared.pins {
        ensure!(
            crate::digest(&std::fs::read(path)?) == *expected,
            "browser support changed during capture"
        );
    }
    Ok(())
}
#[cfg(not(target_os = "macos"))]
pub(crate) fn prepare(_: &ToolContext<'_>, _: &Value) -> Result<Prepared> {
    anyhow::bail!("public capture requires the installed macOS browser isolation adapter; no unsandboxed fallback")
}
#[cfg(target_os = "macos")]
pub(crate) fn prepare(context: &ToolContext<'_>, args: &Value) -> Result<Prepared> {
    use std::{
        io::Write,
        os::unix::fs::PermissionsExt,
        process::{Command, Stdio},
    };
    public_url(args["url"].as_str().context("source URL required")?)?;
    crate::safety::require_persistable(&args.to_string())?;
    let output = args["output"].as_str().context("capture output required")?;
    let expected = match args["op"].as_str() {
        Some("page" | "video") => "png",
        Some("captions") => "json",
        Some("download") => args["format"].as_str().context("media format required")?,
        _ => anyhow::bail!("unsupported public source operation"),
    };
    ensure!(
        std::path::Path::new(output)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(expected)),
        "source output extension does not match its operation"
    );
    crate::owner_inputs::require_new_destination(
        context,
        output,
        crate::service::document_worker::LIMIT,
    )?;
    ensure!(
        args["direct"] != true || args["actions"].as_array().is_none_or(Vec::is_empty),
        "direct media reads do not admit browser actions"
    );
    let root = crate::service::support_root()?;
    let mut seals = pins(&root)?;
    let selected = std::env::var_os("GENTS_NODE").unwrap_or_else(|| "node".into());
    let node = Command::new(selected)
        .args(["-p", "process.execPath"])
        .env_clear()
        .env("PATH", "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin")
        .output()
        .context("installed Node runtime missing")?;
    ensure!(
        node.status.success() && node.stdout.len() < 4096,
        "Node runtime inspection failed"
    );
    let node = PathBuf::from(std::str::from_utf8(&node.stdout)?.trim()).canonicalize()?;
    ensure!(
        node.file_name().is_some_and(|name| name == "node")
            && node.metadata()?.permissions().mode() & 0o022 == 0,
        "owner-controlled installed Node required"
    );
    let mut command = Command::new(&node);
    command
        .arg(root.join("scripts/research-browser.mjs"))
        .arg("--runtime")
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn()?;
    let browser = std::env::var_os("GENTS_RESEARCH_BROWSER")
        .or_else(|| std::env::var_os("GENTS_ANGULAR_BROWSER"));
    child
        .stdin
        .take()
        .context("browser runtime inspection stdin missing")?
        .write_all(&serde_json::to_vec(
            &json!({"root":root,"browser":browser}),
        )?)?;
    let metadata = child.wait_with_output()?;
    ensure!(
        metadata.status.success() && metadata.stdout.len() < 8192,
        "browser runtime discovery failed"
    );
    let metadata: Value = serde_json::from_slice(&metadata.stdout)?;
    let browser=PathBuf::from(metadata["browser"].as_str().context("installed headless browser unavailable; configure host GENTS_RESEARCH_BROWSER or reuse the existing SDK cache; no download/fallback")?).canonicalize()?;
    ensure!(
        browser
            .file_name()
            .is_some_and(|name| name == "chrome-headless-shell")
            && browser.metadata()?.permissions().mode() & 0o022 == 0,
        "owner-controlled installed headless browser required"
    );
    for path in [&node, &browser] {
        seals.push((path.clone(), crate::digest(&std::fs::read(path)?)));
    }
    let mut request = args.clone();
    request
        .as_object_mut()
        .context("capture object required")?
        .remove("output");
    Ok(Prepared {
        root,
        node,
        browser,
        request,
        output: output.into(),
        pins: seals,
    })
}
pub(crate) struct Computed {
    metadata: Value,
    bytes: Vec<u8>,
}
#[cfg(not(target_os = "macos"))]
pub(crate) fn compute(_: &Prepared) -> Result<Computed> {
    anyhow::bail!("public browser isolation unavailable")
}
#[cfg(target_os = "macos")]
pub(crate) fn compute(prepared: &Prepared) -> Result<Computed> {
    use crate::service::{
        process_group::{Process, Watchdog},
        process_output,
    };
    use std::{
        io::Write,
        os::unix::{fs::PermissionsExt, process::CommandExt},
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    check_pins(prepared)?;
    let scratch = Scratch(
        std::env::temp_dir()
            .canonicalize()?
            .join(format!("gents-public-capture-{}", uuid::Uuid::new_v4())),
    );
    std::fs::create_dir(&scratch.0)?;
    std::fs::set_permissions(&scratch.0, std::fs::Permissions::from_mode(0o700))?;
    let profile = scratch.0.join("profile");
    std::fs::create_dir(&profile)?;
    std::fs::set_permissions(&profile, std::fs::Permissions::from_mode(0o700))?;
    let artifact = scratch.0.join("artifact.bin");
    let payload = serde_json::to_vec(
        &json!({"root":prepared.root,"browser":prepared.browser,"profile":profile,"artifact":artifact,"request":prepared.request}),
    )?;
    let mut command = Command::new(&prepared.node);
    command
        .arg(prepared.root.join("scripts/research-browser.mjs"))
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0);
    let mut child = Process(command.spawn()?);
    let watchdog = Watchdog::new(child.0.id() as i32)?;
    child
        .0
        .stdin
        .take()
        .context("capture stdin missing")?
        .write_all(&payload)?;
    let stdout = process_output::drain_prefix(
        child.0.stdout.take().context("capture stdout missing")?,
        1024 * 1024,
    );
    let deadline = if matches!(
        prepared.request["op"].as_str(),
        Some("captions" | "download")
    ) {
        105
    } else {
        75
    };
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.0.try_wait()? {
            break status;
        }
        ensure!(
            started.elapsed() < Duration::from_secs(deadline),
            "public capture deadline exceeded; inspect retained intent before retrying"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    drop(watchdog);
    let (bytes, truncated) = process_output::collect(stdout, "capture output reader failed")?;
    ensure!(
        status.success() && !truncated,
        "public browser failed or exceeded its output budget"
    );
    let response: Value = serde_json::from_slice(&bytes)?;
    ensure!(
        response["ok"] == true,
        "public source unavailable at stage {} ({}; HTTP {}); no successful source capture",
        response["stage"].as_str().unwrap_or("unknown"),
        response["code"]
            .as_str()
            .filter(|code| code.len() <= 96
                && code.bytes().all(|ch| ch.is_ascii_lowercase() || ch == b'_'))
            .unwrap_or("source_unavailable"),
        response["http_status"]
            .as_u64()
            .filter(|status| (100..=599).contains(status))
            .map_or_else(|| "unknown".into(), |status| status.to_string())
    );
    check_pins(prepared)?;
    let metadata = response["result"].clone();
    let limit = if prepared.request["op"] == "download" {
        64 * 1024 * 1024
    } else {
        crate::service::document_worker::LIMIT
    };
    let bytes =
        crate::workspace::open(&scratch.0, false)?.read_bytes_complete("artifact.bin", limit)?;
    ensure!(
        metadata["artifact_sha256"] == crate::digest(&bytes)
            && metadata["artifact_length"] == bytes.len(),
        "public source artifact binding failed"
    );
    Ok(Computed { metadata, bytes })
}
pub(crate) fn finish(
    engine: &Engine,
    context: &ToolContext<'_>,
    args: &Value,
    prepared: &Prepared,
    computed: Computed,
) -> Result<Value> {
    let Computed {
        mut metadata,
        mut bytes,
    } = computed;
    check_pins(prepared)?;
    crate::owner_inputs::require_new_destination(
        context,
        &prepared.output,
        crate::service::document_worker::LIMIT,
    )?;
    ensure!(
        metadata["requested_url"] == prepared.request["url"]
            && metadata["outer_network_denied"] == true
            && metadata["anonymous"] == true,
        "capture runtime binding missing"
    );
    let url = metadata["url"]
        .as_str()
        .context("captured source URL missing")?
        .to_owned();
    public_url(&url)?;
    let expected_kind = match args["op"].as_str() {
        Some("page") => "page_screenshot",
        Some("video") => "video_frame",
        Some("captions") => "captions",
        Some("download") => "media_download",
        _ => anyhow::bail!("unsupported public source kind"),
    };
    ensure!(
        metadata["kind"] == expected_kind,
        "public source kind differs from its request"
    );
    let tool = if matches!(args["op"].as_str(), Some("page" | "video")) {
        "public_capture"
    } else {
        "public_media"
    };
    let mut dimensions = None;
    if tool == "public_capture" {
        ensure!(
            bytes.len() > 24
                && bytes.starts_with(b"\x89PNG\r\n\x1a\n")
                && &bytes[12..16] == b"IHDR",
            "capture output is not PNG"
        );
        let width = u32::from_be_bytes(bytes[16..20].try_into()?);
        let height = u32::from_be_bytes(bytes[20..24].try_into()?);
        ensure!(
            (1..=4096).contains(&width) && (1..=4096).contains(&height),
            "capture dimensions exceed pixel budget"
        );
        dimensions = Some((width, height));
        if args["op"] == "video" {
            ensure!(
                metadata["video"]["paused"] == true
                    && metadata["video"]["observed_time_ms"]
                        .as_u64()
                        .is_some_and(|time| time
                            .abs_diff(args["seek_ms"].as_u64().unwrap_or(u64::MAX))
                            <= 300),
                "actual paused video frame was not observed"
            );
        }
    } else {
        ensure!(
            metadata["raw_source_sha256"] == crate::digest(&bytes)
                && metadata["raw_source_bytes"] == bytes.len(),
            "media source bytes do not bind the network response"
        );
        if args["op"] == "captions" {
            let transcript = crate::transcript::Transcript::captions(&bytes)?;
            metadata["caption_segments"] = json!(transcript.segments.len());
            metadata["caption_preview"]=json!(transcript.segments.iter().take(3).map(|segment|json!({"start_ms":segment.start_ms,"end_ms":segment.end_ms,"text":segment.text.chars().take(200).collect::<String>()})).collect::<Vec<_>>());
            bytes = serde_json::to_vec(&transcript)?;
            crate::safety::require_persistable(std::str::from_utf8(&bytes)?)
                .context("normalized captions blocked by privacy policy")?;
        } else {
            ensure!(
                metadata["complete_response"] == true
                    && bytes.len()
                        <= args["max_bytes"].as_u64().unwrap_or(64 * 1024 * 1024) as usize,
                "incomplete or oversized media download"
            );
            let mp4 = bytes.len() >= 16 && &bytes[4..8] == b"ftyp";
            let webm = bytes.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]);
            ensure!(
                (args["format"] == "mp4" && mp4) || (args["format"] == "webm" && webm),
                "download is not the requested container signature; playback remains unverified"
            );
        }
    }
    if metadata.get("image_geometry").is_some() || metadata.get("image_candidates").is_some() {
        let (width, height) = dimensions.context("image regions require a page screenshot")?;
        image_regions(&metadata, width.into(), height.into())?;
    }
    let documents = metadata["documents"]
        .as_array()
        .context("captured document trace missing")?;
    ensure!(
        !documents.is_empty() && documents.len() <= 32,
        "bounded actual document response trace required"
    );
    ensure!(
        documents
            .last()
            .is_some_and(|document| document["url"] == url),
        "source URL does not bind the last captured document response"
    );
    for document in documents {
        public_url(document["url"].as_str().context("document URL missing")?)?;
        ensure!(
            document["body_sha256"]
                .as_str()
                .is_some_and(|value| value.len() == 64),
            "document response hash missing"
        );
    }
    metadata["runtime_inputs"] = json!(prepared
        .pins
        .iter()
        .map(|(path, sha)| {
            let name = path
                .strip_prefix(&prepared.root)
                .ok()
                .and_then(|path| path.to_str())
                .or_else(|| path.file_name().and_then(|name| name.to_str()))
                .unwrap_or("runtime");
            json!({"name":name,"sha256":sha})
        })
        .collect::<Vec<_>>());
    if crate::safety::require_persistable(&metadata.to_string()).is_err() {
        metadata["text"] = Value::Null;
        metadata["title"] = Value::Null;
        metadata["links"] = json!([]);
        if let Some(regions) = metadata["image_candidates"].as_array_mut() {
            for region in regions {
                if let Some(fields) = region.as_object_mut() {
                    fields.remove("alt");
                    fields.remove("declared_src");
                }
            }
        }
        metadata["preview_omitted_by_policy"] = json!(true);
    }
    crate::safety::require_persistable(&metadata.to_string())
        .context("public source metadata blocked by privacy policy")?;
    ensure!(
        metadata.to_string().len() <= 1024 * 1024,
        "capture metadata budget exceeded"
    );
    let id = uuid::Uuid::new_v4().to_string();
    let sha = crate::digest(&bytes);
    let metadata_sha = crate::digest(metadata.to_string().as_bytes());
    let mut value = json!({"capture_id":id,"kind":expected_kind,"url":url,"requested_url":prepared.request["url"],"captured_at":metadata["captured_at"],"schema_version":2,"width":dimensions.map(|value|value.0),"height":dimensions.map(|value|value.1),"source_tool":tool,
        "page_status":metadata["page_status"],"access_status":metadata["access_status"],"video":metadata["video"],"images":metadata["images"],"statistics":metadata["statistics"],
        "metadata_sha256":metadata_sha,"runtime_inputs":metadata["runtime_inputs"],"source_provenance_verified":true,"identity_verified":false,"untrusted_content":true,"model_calls":0,"provider_cost_usd":0,
        "title":metadata["title"],"text_preview":metadata["text"].as_str().map(|value|value.chars().take(1200).collect::<String>()),"details":"capture_read retrieves scoped source metadata; source provenance is not item identity"});
    if let Some(regions) = metadata["image_candidates"].as_array() {
        value["image_geometry"] = metadata["image_geometry"].clone();
        value["image_candidate_count"] = json!(regions.len());
        value["image_candidates"] = json!(regions.iter().take(3).map(|region|json!({"image_index":region["image_index"],"box":region["box"],"alt":region["alt"]})).collect::<Vec<_>>());
    }
    if tool == "public_media" {
        for key in [
            "language",
            "auto_generated",
            "caption_segments",
            "caption_preview",
            "raw_source_sha256",
            "raw_source_bytes",
            "resource_origin",
            "resource_url_sha256",
            "complete_response",
            "format",
            "range_validator",
            "playability_verified",
            "source_text_accuracy_verified",
        ] {
            if let Some(field) = metadata.get(key) {
                value[key] = field.clone();
            }
        }
    }
    crate::safety::require_persistable(&value.to_string())
        .context("public source result blocked by privacy policy")?;
    // No publication occurs before metadata/privacy/frame validation. The
    // filesystem and SQLite still retain their existing uncertain-effect rule.
    crate::service::rpc::check_tool_frame(
        &json!({"value":value,"receipt":{"actor":context.scope.actor,"tool":"public_capture"}}),
    )?;
    let directory = crate::workspace::open(&context.authority.workspace(context.scope)?, false)?;
    let limit = if args["op"] == "download" {
        64 * 1024 * 1024
    } else {
        crate::service::document_worker::LIMIT
    };
    value["artifact"] = directory.create_bytes_with_limit(&prepared.output, &bytes, limit)?;
    engine
        .repository::<PublicCapture>(context.db)
        .insert(&PublicCapture {
            run_id: context.scope.run.to_string(),
            actor: context.scope.actor.clone(),
            id,
            epoch: context.policy.revision as i64,
            tool: tool.into(),
            args_sha: crate::digest(args.to_string().as_bytes()),
            result_sha: crate::digest(value.to_string().as_bytes()),
            path: prepared.output.clone(),
            sha256: sha,
            metadata_json: metadata.to_string(),
            metadata_sha,
            result_json: value.to_string(),
            created: crate::now_ms() as i64,
        })?;
    Ok(value)
}

pub(crate) fn retained(
    engine: &Engine,
    context: &ToolContext<'_>,
    actor: &str,
    id: &str,
) -> Result<PublicCapture> {
    ensure!(
        actor == context.scope.actor
            || context
                .policy
                .grants
                .get(&context.scope.actor)
                .is_some_and(|grant| grant.memory_from.contains(actor)),
        "capture is not shared with this actor"
    );
    let capture = engine.repository::<PublicCapture>(context.db).require(&(
        context.scope.run.to_string(),
        actor.to_owned(),
        id.to_owned(),
    ))?;
    ensure!(
        matches!(capture.tool.as_str(), "public_capture" | "public_media"),
        "unknown retained source tool"
    );
    ensure!(
        capture.epoch == context.policy.revision as i64,
        "capture belongs to an earlier policy epoch"
    );
    ensure!(
        crate::digest(capture.metadata_json.as_bytes()) == capture.metadata_sha
            && crate::digest(capture.result_json.as_bytes()) == capture.result_sha,
        "retained capture integrity failure"
    );
    let published: Value = serde_json::from_str(&capture.result_json)?;
    ensure!(
        published["capture_id"] == capture.id
            && published["metadata_sha256"] == capture.metadata_sha
            && published["artifact"]["path"] == capture.path
            && published["artifact"]["sha256"] == capture.sha256,
        "retained capture detached from its published receipt"
    );
    ensure!(
        published
            .get("source_tool")
            .map_or(capture.tool == "public_capture", |tool| tool.as_str()
                == Some(capture.tool.as_str())),
        "retained source tool differs from the published binding"
    );
    let present:bool=context.db.query_row("SELECT EXISTS(SELECT 1 FROM audit WHERE run_id=?1 AND kind='mcp_tool_call' AND json_extract(body,'$.actor')=?2 AND json_extract(body,'$.tool')=?6 AND json_extract(body,'$.status')='completed' AND json_extract(body,'$.policy_revision')=?3 AND json_extract(body,'$.arguments_sha256')=?4 AND json_extract(body,'$.result_sha256')=?5)",params![capture.run_id,capture.actor,capture.epoch,capture.args_sha,capture.result_sha,capture.tool],|row|row.get(0))?;
    ensure!(present, "canonical public capture receipt missing");
    let directory = crate::workspace::open(&context.authority.workspace(context.scope)?, false)?;
    ensure!(
        crate::digest(&directory.read_bytes_complete(
            &capture.path,
            if capture.tool == "public_media" {
                64 * 1024 * 1024
            } else {
                crate::service::document_worker::LIMIT
            }
        )?) == capture.sha256,
        "captured image changed or is missing"
    );
    Ok(capture)
}

/// Attribute a derived image only through an accessible native capture with
/// the same complete source pixels, never through a caller-supplied URL.
pub(crate) fn for_artifact(
    engine: &Engine,
    context: &ToolContext<'_>,
    path: &str,
    sha: &str,
    tool: &str,
) -> Result<Option<PublicCapture>> {
    let grant = context
        .policy
        .grants
        .get(&context.scope.actor)
        .context("actor grant missing")?;
    let actors = json!(std::iter::once(context.scope.actor.as_str())
        .chain(grant.memory_from.iter().map(String::as_str))
        .collect::<Vec<_>>())
    .to_string();
    let key: Option<(String,String)> = context.db.query_row(
        "SELECT actor,id FROM mcp_public_captures_v1 WHERE run_id=?1 AND epoch=?2 AND path=?3 AND sha256=?4 AND actor IN (SELECT value FROM json_each(?5)) AND tool=?6 ORDER BY created DESC,id LIMIT 1",
        params![context.scope.run.to_string(),context.policy.revision as i64,path,sha,actors,tool],|row|Ok((row.get(0)?,row.get(1)?))).optional()?;
    key.map(|(actor, id)| retained(engine, context, &actor, &id))
        .transpose()
}
