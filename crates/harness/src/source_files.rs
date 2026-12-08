//! Owner-supplied bytes stay outside inference and are staged only at approved admission.
use anyhow::{ensure, Context, Result};
use gents_local_mcp::service::document_worker;
use rusqlite::{params, Connection};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;
use uuid::Uuid;

pub const MAX_UPLOAD_BYTES: usize = document_worker::LIMIT;
pub const MAX_WIRE_BYTES: usize = 20 * 1024 * 1024;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Upload {
    id: String,
    path: String,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    bytes_hex: Option<String>,
}
pub(crate) struct Prepared(Vec<(Value, String)>);
pub(crate) fn inventory_metadata(body: &Value) -> Vec<&Value> {
    body["source_files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|manifest| manifest["source_kind"] == "inventory_document")
        .collect()
}
pub(crate) fn image_metadata(body: &Value) -> Vec<&Value> {
    body["source_files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|manifest| manifest["source_kind"] == "image_reference")
        .collect()
}
pub(crate) fn validate_inventory_sources(body: &Value, proposal: &Value) -> Result<()> {
    for source in proposal["native_contracts"]["sources"]
        .as_array()
        .into_iter()
        .flatten()
    {
        if source["tool"] == "table_read_json" {
            ensure!(!inventory_metadata(body).iter().any(|file| file["path"] == source["arguments"]["path"]),
                "table_read_json reads JSON tables, not attached CSV/XLSX inventory documents; select a compatible registered document reader");
        }
    }
    Ok(())
}
fn install(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS ceo_source_files(session TEXT NOT NULL,id TEXT NOT NULL,manifest TEXT NOT NULL,content TEXT NOT NULL,PRIMARY KEY(session,id));")?;
    Ok(())
}
fn content(manifest: &Value, encoded: &str) -> Result<Vec<u8>> {
    let bytes = match manifest.get("encoding") {
        None => encoded.as_bytes().to_vec(),
        Some(value) if value == "hex" => document_worker::unhex(encoded)?,
        _ => anyhow::bail!("unsupported retained source encoding"),
    };
    ensure!(
        bytes.len() <= MAX_UPLOAD_BYTES
            && manifest["sha256"] == gents_local_mcp::digest(&bytes)
            && manifest["bytes"] == bytes.len(),
        "retained source bytes differ from manifest"
    );
    Ok(bytes)
}
fn stored(db: &Connection, session: Uuid) -> Result<Vec<(Value, Vec<u8>)>> {
    install(db)?;
    let mut query =
        db.prepare("SELECT manifest,content FROM ceo_source_files WHERE session=?1 ORDER BY id")?;
    let rows = query
        .query_map([session.to_string()], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(|(manifest, encoded)| {
            let manifest: Value = serde_json::from_str(&manifest)?;
            let bytes = content(&manifest, &encoded)?;
            Ok((manifest, bytes))
        })
        .collect()
}
/// Authenticate the owner first, then run this byte-only preflight outside any
/// planning writer transaction. No inference, grants, paths in Python or network.
pub(crate) fn prepare(incoming: &Value) -> Result<Prepared> {
    let uploads: Vec<Upload> = serde_json::from_value(if incoming.is_null() {
        json!([])
    } else {
        incoming.clone()
    })?;
    ensure!(uploads.len() <= 8, "at most eight attached files");
    let mut result = Vec::new();
    let mut total = 0;
    let mut json_total = 0;
    for upload in uploads {
        ensure!(
            crate::ceo_contracts::valid_id(&upload.id),
            "invalid attached input id"
        );
        ensure!(
            upload.path.len() <= 120
                && !upload.path.starts_with('.')
                && upload
                    .path
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)),
            "attached sources require a plain filename"
        );
        let extension = Path::new(&upload.path)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let image = matches!(extension.as_str(), "png" | "jpg" | "jpeg" | "webp");
        let (bytes, encoded, binary, source_kind) =
            if extension == "json" && upload.path.ends_with(".json") {
                ensure!(
                    upload.bytes_hex.is_none(),
                    "JSON attachments require exact UTF-8 text"
                );
                let text = upload.text.context("JSON attachment text required")?;
                gents_local_mcp::functions::validate_table_text(&text)?;
                json_total += text.len();
                (text.as_bytes().to_vec(), text, false, "table")
            } else if image {
                ensure!(
                    upload.text.is_none(),
                    "image attachments require hex-encoded bytes"
                );
                let encoded = upload
                    .bytes_hex
                    .context("image attachment bytes_hex required")?;
                let bytes = document_worker::unhex(&encoded)?;
                ensure!(!bytes.is_empty(), "attached image is empty");
                (bytes, encoded, true, "image")
            } else {
                ensure!(
                    matches!(extension.as_str(), "csv" | "xlsx") && upload.text.is_none(),
                    "attach JSON tables or hex-encoded CSV/XLSX documents"
                );
                let encoded = upload
                    .bytes_hex
                    .context("CSV/XLSX attachment bytes_hex required")?;
                let bytes = document_worker::unhex(&encoded)?;
                ensure!(!bytes.is_empty(), "attached document is empty");
                (bytes, encoded, true, "table")
            };
        total += bytes.len();
        ensure!(
            total <= MAX_UPLOAD_BYTES && json_total <= 32768,
            "attached sources exceed 8 MiB total or 32768 JSON bytes"
        );
        ensure!(
            !result
                .iter()
                .any(|(m, _): &(Value, String)| m["id"] == upload.id
                    || m["path"]
                        .as_str()
                        .is_some_and(|p| p.eq_ignore_ascii_case(&upload.path))),
            "attached input IDs and paths must be unique"
        );
        let mut manifest = json!({"id":upload.id,"path":upload.path,"bytes":bytes.len(),"sha256":gents_local_mcp::digest(&bytes)});
        if binary {
            manifest["encoding"] = json!("hex");
            manifest["source_kind"] = json!(if source_kind == "image" {
                "image_reference"
            } else {
                "inventory_document"
            });
            manifest["format"] = json!(extension);
        }
        result.push((manifest, encoded));
    }
    // All byte/count/identity checks precede process work. The caller has not
    // opened a planning transaction and nothing is retained on parser failure.
    for (manifest, encoded) in &mut result {
        if manifest["source_kind"] == "image_reference" {
            let described =
                document_worker::transform_image(&json!({"op":"inspect","source_hex":encoded}))?;
            manifest["image"] = described;
        } else if manifest["encoding"] == "hex" {
            let described = document_worker::transform(
                &json!({"op":"inspect","format":manifest["format"],"source_hex":encoded}),
            )?;
            manifest["document"] = described;
        }
        crate::security::require_persistable(&manifest.to_string())?;
    }
    Ok(Prepared(result))
}
fn descriptor(body: &mut Value, manifest: &Value) -> Result<()> {
    if manifest.get("encoding").is_none() {
        let input = json!([{"id":manifest["id"],"tool":"table_read_json","arguments":{"path":manifest["path"],"expected_sha256":manifest["sha256"]}}]);
        body["source_inputs"] = crate::ceo_contracts::merge_inputs(&body["source_inputs"], &input)?;
    } else {
        ensure!(
            !body["source_inputs"]
                .as_array()
                .is_some_and(|inputs| inputs.iter().any(|input| input["id"] == manifest["id"])),
            "inventory attachment id conflicts with a native input"
        );
    }
    Ok(())
}
/// Runs inside the existing planning transaction; prepared bytes cannot install
/// tool policy or force a workflow. A rejected turn retains no attachment.
pub(crate) fn retain_prepared(
    db: &Connection,
    session: Uuid,
    body: &mut Value,
    prepared: &Prepared,
) -> Result<()> {
    install(db)?;
    for (manifest, encoded) in &prepared.0 {
        descriptor(body, manifest)?;
        let bytes = content(manifest, encoded)?;
        let existing = stored(db, session)?;
        if let Some((old, old_bytes)) = existing.iter().find(|(m, _)| m["id"] == manifest["id"]) {
            ensure!(
                old == manifest && *old_bytes == bytes,
                "attached input ids are immutable; start a new conversation"
            );
        } else {
            ensure!(
                !existing.iter().any(|(m, _)| m["path"]
                    .as_str()
                    .is_some_and(|p| p.eq_ignore_ascii_case(manifest["path"].as_str().unwrap()))),
                "attached source paths must be unique"
            );
            db.execute(
                "INSERT INTO ceo_source_files VALUES(?1,?2,?3,?4)",
                params![
                    session.to_string(),
                    manifest["id"].as_str().unwrap(),
                    manifest.to_string(),
                    encoded
                ],
            )?;
        }
    }
    let retained = stored(db, session)?;
    ensure!(
        retained.len() <= 8
            && retained.iter().map(|(_, b)| b.len()).sum::<usize>() <= MAX_UPLOAD_BYTES
            && retained
                .iter()
                .filter(|(m, _)| m.get("encoding").is_none())
                .map(|(_, b)| b.len())
                .sum::<usize>()
                <= 32768,
        "attached sources exceed file or byte limits"
    );
    for (manifest, _) in &retained {
        descriptor(body, manifest)?;
    }
    let manifests = json!(retained.iter().map(|(m, _)| m).collect::<Vec<_>>());
    ensure!(
        manifests.to_string().len() <= 16384,
        "attachment metadata exceeds planning budget"
    );
    if !retained.is_empty() {
        body["source_files"] = manifests;
    }
    Ok(())
}
#[cfg(test)]
pub fn retain(db: &Connection, session: Uuid, body: &mut Value, incoming: &Value) -> Result<()> {
    retain_prepared(db, session, body, &prepare(incoming)?)
}
/// Descriptor-relative no-replace staging preserves matching partial work and
/// rejects conflicts. Approved source bytes are never normalized or overwritten.
pub fn stage(
    db: &Connection,
    root: &Path,
    company: &str,
    run: Uuid,
    intake: &Value,
) -> Result<Value> {
    if intake["ceo_source_files"].is_null() {
        return Ok(Value::Null);
    }
    let session = Uuid::parse_str(
        intake["ceo_planning_id"]
            .as_str()
            .context("attachments require planning session")?,
    )?;
    let retained = stored(db, session)?;
    let manifests = json!(retained.iter().map(|(m, _)| m).collect::<Vec<_>>());
    ensure!(
        !retained.is_empty() && manifests == intake["ceo_source_files"],
        "frozen attachment manifests differ from retained sources"
    );
    crate::owner_staging::stage(root, company, run, &retained)?;
    Ok(
        json!({"planning_id":session,"files":manifests,"provider_cost_usd":0,"authority":"owner attachments only; no tool grants added"}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_format_check_does_not_treat_binary_documents_as_fixed_json() {
        let body = json!({"source_files":[{"path":"items.csv","source_kind":"inventory_document"},{"path":"items.xlsx","source_kind":"inventory_document"},{"path":"other.json"}]});
        for path in ["items.csv", "items.xlsx"] {
            let mut proposal = json!({"native_contracts":{"sources":[{"tool":"table_read_json","arguments":{"path":path}}]}});
            assert!(validate_inventory_sources(&body, &proposal).is_err());
            proposal["native_contracts"]["sources"][0]["tool"] = json!("table_document");
            assert!(validate_inventory_sources(&body, &proposal).is_ok());
        }
        assert!(validate_inventory_sources(&body,&json!({"native_contracts":{"sources":[{"tool":"table_read_json","arguments":{"path":"other.json"}}]}})).is_ok());
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn thousand_row_csv_is_retained_exactly_without_forcing_a_source_graph() {
        let (root, db, id, mut body) = setup();
        let bytes =
            format!("ID,Description\r\n{}", "00001,same item\r\n".repeat(1000)).into_bytes();
        let uploads = json!([{"id":"inventory","path":"inventory.CSV","bytes_hex":document_worker::hex(&bytes)}]);
        retain(&db, id, &mut body, &uploads).unwrap();
        assert_eq!(body["source_inputs"], json!([]));
        assert_eq!(body["source_files"][0]["document"]["total_rows"], 1000);
        assert!(!body.to_string().contains("same item"));
        assert!(!body.to_string().contains("bytes_hex"));
        assert_eq!(inventory_metadata(&body).len(), 1);
        let run = Uuid::new_v4();
        let intake = json!({"ceo_planning_id":id,"ceo_source_files":body["source_files"]});
        stage(&db, &root, "one", run, &intake).unwrap();
        let path = root.join(format!(
            "data/companies/one/runs/{run}/workspace/inventory.CSV"
        ));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::write(&path, b"ID\nchanged\n").unwrap();
        assert!(stage(&db, &root, "one", run, &intake).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"ID\nchanged\n");
        let mut conflict = json!({"source_inputs":[{"id":"inventory","tool":"table_read_json","arguments":{"path":"other.json"}}]});
        assert!(retain(&db, Uuid::new_v4(), &mut conflict, &uploads).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn failed_document_preflight_retains_nothing() {
        let (root, db, id, mut body) = setup();
        let invalid = json!([{"id":"inventory","path":"inventory.csv","bytes_hex":document_worker::hex(b"ID,ID\n1,2\n")}]);
        assert!(retain(&db, id, &mut body, &invalid).is_err());
        assert!(stored(&db, id).unwrap().is_empty());
        for value in [
            json!([{"id":"empty","path":"empty.csv","bytes_hex":""}]),
            json!([{"id":"mixed","path":"bad.csv","bytes_hex":"00","text":"[]"}]),
            json!([{"id":"binary-json","path":"bad.json","bytes_hex":"5b5d"}]),
        ] {
            assert!(prepare(&value).is_err());
        }
        std::fs::remove_dir_all(root).unwrap();
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn xlsx_stages_binary_bytes_and_preserves_sheet_metadata() {
        let generated=document_worker::transform(&json!({"op":"create","format":"xlsx","columns":["ID","Description"],"rows":[{"ID":"00001","Description":"same item"}]})).unwrap();
        let encoded = generated["output_hex"].as_str().unwrap();
        let bytes = document_worker::unhex(encoded).unwrap();
        assert!(std::str::from_utf8(&bytes).is_err());
        let (root, db, id, mut body) = setup();
        retain(
            &db,
            id,
            &mut body,
            &json!([{"id":"inventory","path":"inventory.xlsx","bytes_hex":encoded}]),
        )
        .unwrap();
        assert_eq!(
            body["source_files"][0]["document"],
            json!({"format":"xlsx","sheets":["Sheet"],"table_data_read":false})
        );
        assert_eq!(body["source_inputs"], json!([]));
        let run = Uuid::new_v4();
        stage(
            &db,
            &root,
            "one",
            run,
            &json!({"ceo_planning_id":id,"ceo_source_files":body["source_files"]}),
        )
        .unwrap();
        assert_eq!(
            std::fs::read(root.join(format!(
                "data/companies/one/runs/{run}/workspace/inventory.xlsx"
            )))
            .unwrap(),
            bytes
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn image_preflight_retains_pixels_as_hash_bound_reference_metadata() {
        let png = "89504e470d0a1a0a0000000d4948445200000001000000010804000000b51c0c020000000b4944415478da6364f80f00010501012718e3660000000049454e44ae426082";
        let (root, db, id, mut body) = setup();
        retain(
            &db,
            id,
            &mut body,
            &json!([{"id":"egg","path":"egg.png","bytes_hex":png}]),
        )
        .unwrap();
        assert_eq!(body["source_files"][0]["source_kind"], "image_reference");
        assert_eq!(body["source_files"][0]["format"], "png");
        assert_eq!(body["source_files"][0]["image"]["source_width"], 1);
        assert_eq!(body["source_files"][0]["image"]["source_height"], 1);
        assert_eq!(image_metadata(&body).len(), 1);
        assert!(!body.to_string().contains(png));
        let run = Uuid::new_v4();
        stage(
            &db,
            &root,
            "one",
            run,
            &json!({"ceo_planning_id":id,"ceo_source_files":body["source_files"]}),
        )
        .unwrap();
        assert_eq!(
            std::fs::read(root.join(format!("data/companies/one/runs/{run}/workspace/egg.png")))
                .unwrap(),
            document_worker::unhex(png).unwrap()
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn document_and_image_preflights_fail_closed_without_platform_isolation() {
        let (root, db, id, mut body) = setup();
        let original = body.clone();
        for path in ["inventory.csv", "inventory.xlsx", "reference.png"] {
            let incoming = json!([{"id":"input","path":path,
                "bytes_hex":document_worker::hex(b"ID\n00001\n")}]);
            let error = retain(&db, id, &mut body, &incoming).unwrap_err();
            assert!(error.to_string().contains("isolation"), "{error}");
            assert!(stored(&db, id).unwrap().is_empty());
            assert_eq!(body, original);
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    fn setup() -> (std::path::PathBuf, Connection, Uuid, Value) {
        let root = std::env::temp_dir().join(format!("gents-attachments-{}", Uuid::new_v4()));
        crate::company::operation(
            &root,
            "one",
            "alice",
            &json!({"op":"register","name":"fixture"}),
        )
        .unwrap();
        let root = root.canonicalize().unwrap();
        let db = crate::company::connect(&root, "one", "alice", false).unwrap();
        (root, db, Uuid::new_v4(), json!({"source_inputs":[]}))
    }
    fn upload() -> Value {
        json!([{"id":"input","path":"source.json","text":"[ {\"n\": 2, \"enabled\": true} ]\n"}])
    }
    #[test]
    fn exact_bytes_staged_idempotently_only_for_matching_frozen_manifest() {
        let (root, db, id, mut body) = setup();
        retain(&db, id, &mut body, &upload()).unwrap();
        assert!(!body.to_string().contains("enabled"));
        assert_eq!(
            body["source_inputs"][0]["arguments"]["expected_sha256"],
            body["source_files"][0]["sha256"]
        );
        let run = Uuid::new_v4();
        let intake = json!({"ceo_planning_id":id,"ceo_source_files":body["source_files"]});
        let receipt = stage(&db, &root, "one", run, &intake).unwrap();
        assert_eq!(receipt["files"], body["source_files"]);
        let file = root.join(format!(
            "data/companies/one/runs/{run}/workspace/source.json"
        ));
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            upload()[0]["text"].as_str().unwrap()
        );
        assert_eq!(stage(&db, &root, "one", run, &intake).unwrap(), receipt);
        let mut bad = intake.clone();
        bad["ceo_source_files"][0]["sha256"] = json!("0".repeat(64));
        assert!(stage(&db, &root, "one", run, &bad).is_err());
        std::fs::write(&file, "[]").unwrap();
        assert!(stage(&db, &root, "one", run, &intake).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "[]");
        assert!(crate::company::connect(&root, "one", "bob", false).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn company_admission_requires_approval_and_audits_staged_bytes() {
        let (root, db, id, mut body) = setup();
        retain(&db, id, &mut body, &upload()).unwrap();
        let run = Uuid::new_v4();
        let intake = json!({"idea":"Use attached data","ceo_planning_id":id,"ceo_source_files":body["source_files"]});
        db.execute(
            "INSERT INTO jobs VALUES(?1,?2,'fixture',NULL,'draft')",
            params![run.to_string(), intake.to_string()],
        )
        .unwrap();
        assert!(crate::company::admit(&root, "one", "alice", run, "Use attached data").is_err());
        let workspace = root.join(format!("data/companies/one/runs/{run}/workspace"));
        assert!(!workspace.exists());
        db.execute("UPDATE jobs SET state='approved'", []).unwrap();
        assert!(crate::company::admit(&root, "one", "alice", run, "Changed task").is_err());
        assert!(!workspace.exists());
        crate::company::admit(&root, "one", "alice", run, "Use attached data").unwrap();
        assert!(workspace.join("source.json").is_file());
        let event: String = db
            .query_row(
                "SELECT body FROM audit WHERE kind='owner_source_files_staged'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!(!event.contains("enabled"));
        assert_eq!(
            serde_json::from_str::<Value>(&event).unwrap()["files"],
            body["source_files"]
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn attachment_validation_and_immutability() {
        let (root, mut db, id, mut body) = setup();
        {
            let tx = db.transaction().unwrap();
            retain(&tx, id, &mut body, &upload()).unwrap();
            tx.commit().unwrap();
        }
        for change in [
            json!({"text":"[]"}),
            json!({"path":"../source.json"}),
            json!({"text":"[{\"n\":1,\"n\":2}]"}),
            json!({"text":"[{\"n\":{\"x\":2}}]"}),
            json!({"text":" ".repeat(8193)}),
            json!({"unexpected":true}),
        ] {
            let mut altered = upload();
            for (key, value) in change.as_object().unwrap() {
                altered[0][key] = value.clone();
            }
            let tx = db.transaction().unwrap();
            assert!(retain(&tx, id, &mut body.clone(), &altered).is_err());
        }
        let tx = db.transaction().unwrap();
        let mut duplicate = upload();
        duplicate[0]["id"] = json!("second");
        assert!(retain(&tx, id, &mut body.clone(), &duplicate).is_err());
        drop(tx);
        assert_eq!(stored(&db, id).unwrap().len(), 1);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn staging_rejects_symlinks_and_corrupt_retained_bytes() {
        let (root, db, id, mut body) = setup();
        retain(&db, id, &mut body, &upload()).unwrap();
        let run = Uuid::new_v4();
        let workspace = root.join(format!("data/companies/one/runs/{run}/workspace"));
        std::fs::create_dir_all(&workspace).unwrap();
        let outside = root.join("outside");
        std::fs::write(&outside, "unchanged").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, workspace.join("source.json")).unwrap();
        let intake = json!({"ceo_planning_id":id,"ceo_source_files":body["source_files"]});
        #[cfg(unix)]
        assert!(stage(&db, &root, "one", run, &intake).is_err());
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "unchanged");
        db.execute("UPDATE ceo_source_files SET content='[]'", [])
            .unwrap();
        assert!(stage(&db, &root, "one", Uuid::new_v4(), &intake).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
