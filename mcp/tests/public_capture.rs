#![cfg(target_os = "macos")]
mod support;
use gents_local_mcp::{governance, Registry};
use serde_json::json;
use std::path::PathBuf;

fn file(f: &support::Fixture, name: &str) -> PathBuf {
    f.root
        .join("data/companies/fixture/runs")
        .join(f.scope.run.to_string())
        .join("workspace")
        .join(name)
}
fn grant(f: &support::Fixture) {
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    for permissions in [&mut policy.ceilings, &mut policy.grants] {
        for actor in ["Worker", "Reader", "Outsider"] {
            permissions.get_mut(actor).unwrap().tools.extend(
                [
                    "public_capture:page",
                    "public_media:captions",
                    "public_media:download",
                    "transcript_match",
                    "capture_read",
                    "image_asset",
                    "item_batch",
                ]
                .map(str::to_owned),
            );
        }
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
}

#[test]
fn capture_requires_grants_strict_schema_and_a_new_nonfrozen_destination() {
    let f = support::Fixture::new();
    let registry = Registry::new();
    let args = json!({"op":"page","url":"https://example.org/","output":"page.png"});
    assert!(registry
        .call(&f.authority, &f.scope, "public_capture", args.clone())
        .is_err());
    grant(&f);
    let mut invalid = args.clone();
    invalid["browser"] = json!("/arbitrary");
    assert!(registry
        .call(&f.authority, &f.scope, "public_capture", invalid)
        .is_err());
    let mut video = args.clone();
    video["op"] = json!("video");
    video["seek_ms"] = json!(1000);
    assert!(registry
        .call(&f.authority, &f.scope, "public_capture", video)
        .is_err());
    std::fs::create_dir_all(file(&f, "page.png").parent().unwrap()).unwrap();
    std::fs::write(file(&f, "page.png"), b"preserve existing file").unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "public_capture", args.clone())
        .unwrap_err()
        .to_string()
        .contains("exists"));
    std::fs::remove_file(file(&f, "page.png")).unwrap();
    let db = f.db();
    let frozen = json!({"ceo_source_files":[{"path":"page.png"}]});
    db.execute("UPDATE jobs SET intake=?1", [frozen.to_string()])
        .unwrap();
    let mut unsupported = args.clone();
    unsupported["url"] = json!("http://example.org/");
    assert!(registry
        .call(&f.authority, &f.scope, "public_capture", unsupported)
        .is_err());
    let dispatches: i64 = db
        .query_row(
            "SELECT count(*) FROM audit WHERE kind='mcp_tool_dispatch'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "public_capture", args.clone())
        .unwrap_err()
        .to_string()
        .contains("frozen"));
    assert_eq!(dispatches, 0);
    assert!(!file(&f, "page.png").exists());
}

#[test]
fn retained_metadata_and_pixels_cannot_detach_from_the_canonical_result() {
    use gents_local_mcp::{
        repository::{entities::PublicCapture, Engine},
        service::audit::{AuditSink, SqliteAudit},
    };
    let f = support::Fixture::new();
    grant(&f);
    let registry = Registry::new();
    std::fs::create_dir_all(file(&f, "fixture.png").parent().unwrap()).unwrap();
    // Deliberately synthetic persistence fixture, no browser or real capture.
    let bytes = b"synthetic persistence pixels";
    std::fs::write(file(&f, "fixture.png"), bytes).unwrap();
    std::fs::write(file(&f, "other.png"), b"different pixels").unwrap();
    let metadata = json!({"text":"synthetic captured text"}).to_string();
    let sha = gents_local_mcp::digest(bytes);
    let metadata_sha = gents_local_mcp::digest(metadata.as_bytes());
    let id = uuid::Uuid::new_v4().to_string();
    let result = json!({"capture_id":id,"metadata_sha256":metadata_sha,"artifact":{"path":"fixture.png","sha256":sha}});
    let args_sha = gents_local_mcp::digest(b"synthetic arguments");
    let db = f.db();
    Engine::default()
        .repository::<PublicCapture>(&db)
        .insert(&PublicCapture {
            run_id: f.scope.run.to_string(),
            actor: f.scope.actor.clone(),
            id: id.clone(),
            epoch: 2,
            tool: "public_capture".into(),
            args_sha: args_sha.clone(),
            result_sha: gents_local_mcp::digest(result.to_string().as_bytes()),
            path: "fixture.png".into(),
            sha256: sha,
            metadata_json: metadata.clone(),
            metadata_sha: metadata_sha.clone(),
            result_json: result.to_string(),
            created: 0,
        })
        .unwrap();
    let receipt = gents_local_mcp::service::rpc::native_receipt(
        &f.scope,
        "public_capture",
        &args_sha,
        &result,
        2,
        false,
    )
    .unwrap();
    SqliteAudit
        .record(&db, f.scope.run, "mcp_tool_call", &receipt)
        .unwrap();
    let read = json!({"capture_id":id});
    assert!(registry
        .call(&f.authority, &f.scope, "capture_read", read.clone())
        .is_ok());
    let changed = json!({"text":"different metadata with a recomputed local hash"}).to_string();
    db.execute(
        "UPDATE mcp_public_captures_v1 SET metadata_json=?1,metadata_sha=?2",
        rusqlite::params![changed, gents_local_mcp::digest(changed.as_bytes())],
    )
    .unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "capture_read", read.clone())
        .is_err());
    db.execute("UPDATE mcp_public_captures_v1 SET metadata_json=?1,metadata_sha=?2,path='other.png',sha256=?3",rusqlite::params![metadata,metadata_sha,gents_local_mcp::digest(b"different pixels")]).unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "capture_read", read.clone())
        .is_err());
    db.execute(
        "UPDATE mcp_public_captures_v1 SET path='fixture.png',sha256=?1",
        [gents_local_mcp::digest(bytes)],
    )
    .unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "capture_read", read.clone())
        .is_ok());
    db.execute("DELETE FROM audit WHERE kind='mcp_tool_call'", [])
        .unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "capture_read", read)
        .is_err());
}

#[test]
fn media_limit_is_explicit_and_does_not_expand_existing_text_or_binary_writes() {
    let f = support::Fixture::new();
    let path = file(&f, "unused");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let directory =
        gents_local_mcp::workspace::open(&path.parent().unwrap().canonicalize().unwrap(), false)
            .unwrap();
    let bytes = vec![42; 8 * 1024 * 1024 + 1];
    assert!(directory.create_bytes("old-limit.bin", &bytes).is_err());
    assert!(!file(&f, "old-limit.bin").exists());
    assert!(directory
        .create_bytes_with_limit("too-large-limit.bin", b"x", 64 * 1024 * 1024 + 1)
        .is_err());
    directory
        .create_bytes_with_limit("media.bin", &bytes, 64 * 1024 * 1024)
        .unwrap();
    assert_eq!(
        directory
            .read_bytes_complete("media.bin", 64 * 1024 * 1024)
            .unwrap(),
        bytes
    );
    assert!(directory
        .read_complete("media.bin", 64 * 1024 * 1024)
        .is_err());
    assert!(directory
        .create_bytes_with_limit("media.bin", b"replacement", 64 * 1024 * 1024)
        .is_err());
    assert_eq!(
        directory
            .read_bytes_complete("media.bin", 64 * 1024 * 1024)
            .unwrap(),
        bytes
    );
}

#[test]
fn source_schema_upgrade_keeps_historical_records_and_defaults_their_producer() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE mcp_public_captures_v1(run_id TEXT NOT NULL,actor TEXT NOT NULL,id TEXT NOT NULL,epoch INTEGER NOT NULL,args_sha TEXT NOT NULL,result_sha TEXT NOT NULL,path TEXT NOT NULL,sha256 TEXT NOT NULL,metadata_json TEXT NOT NULL,metadata_sha TEXT NOT NULL,result_json TEXT NOT NULL,created INTEGER NOT NULL,PRIMARY KEY(run_id,actor,id));INSERT INTO mcp_public_captures_v1 VALUES('run','Worker','retained',1,'args','result','old.png','sha','{}','meta','{}',0);").unwrap();
    gents_local_mcp::public_capture::install(&db).unwrap();
    gents_local_mcp::public_capture::install(&db).unwrap();
    let record: (String, String, String) = db
        .query_row(
            "SELECT id,path,tool FROM mcp_public_captures_v1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        record,
        ("retained".into(), "old.png".into(), "public_capture".into())
    );
}

#[test]
fn capture_date_representation_keeps_the_identifier_gate_active() {
    // This is a synthetic 13-digit epoch value whose digits happen to satisfy
    // Luhn. Changing source timestamp representation must not relax detection
    // of standalone numbers in content, captions or caller-supplied JSON.
    let epoch = (1795390000000u64..1795390000100)
        .find(|value| !gents_local_mcp::safety::assess(&value.to_string()).persisted)
        .unwrap();
    assert!(gents_local_mcp::safety::require_persistable(
        &json!({"captured_at_ms":epoch}).to_string()
    )
    .is_err());
    assert!(gents_local_mcp::safety::require_persistable(
        r#"{"captured_at":"2026-11-22T01:00:00.000Z"}"#
    )
    .is_ok());
    assert!(
        gents_local_mcp::safety::require_persistable(r#"{"text":"4111111111111111"}"#).is_err()
    );
}

#[test]
#[ignore = "explicit bounded real public-caption/video download trial; no model or account access"]
fn actual_public_media_captions_and_complete_video_keep_native_source_lineage() {
    use serde_json::Value;
    let f = support::Fixture::new();
    grant(&f);
    let registry = Registry::new();
    std::fs::create_dir_all(file(&f, "items.csv").parent().unwrap()).unwrap();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned();
    let evidence = root
        .join("data/public-media-trials")
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&evidence).unwrap();
    let captions = json!({"op":"captions","url":"https://developer.mozilla.org/shared-assets/misc/sintel-en.vtt","direct":true,"output":"captions.json"});
    let download = json!({"op":"download","url":"https://media.w3.org/2010/05/sintel/trailer.mp4","direct":true,"format":"mp4","max_bytes":8*1024*1024,"output":"source.mp4"});
    let sources = [
        "mcp/src/public_capture.rs",
        "mcp/src/transcript.rs",
        "mcp/src/workspace.rs",
        "mcp/src/functions/transcript_match.rs",
        "scripts/research-browser.mjs",
        "scripts/public-media.mjs",
        "scripts/browser-public-http.mjs",
        "scripts/public-network.mjs",
        "config/public-network-policy.json",
    ]
    .into_iter()
    .map(|name| {
        (
            name,
            gents_local_mcp::digest(&std::fs::read(root.join(name)).unwrap()),
        )
    })
    .collect::<std::collections::BTreeMap<_, _>>();
    std::fs::write(evidence.join("criteria.json"),json!({"scope":"actual public media source infrastructure, not a CEO/exact-item task","source_documentation":"https://developer.mozilla.org/en-US/docs/Web/Media/Guides/Audio_and_video_delivery/Adding_captions_and_subtitles_to_HTML5_video","video_source_documentation":"https://www.w3.org/wiki/VTT_Concepts","caption_video_alignment_verified":false,"sources":sources,"test_binary_sha256":gents_local_mcp::digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"captions":captions,"download":download,"minimum_caption_segments":1,"maximum_video_bytes":8*1024*1024,"minimum_video_duration_seconds":1,"maximum_video_duration_seconds":300,"require_audio_and_video_streams":true,"model_calls":0,"provider_cost_usd":0}).to_string()).unwrap();
    let call = |args: Value, label: &str| {
        let result = registry.call(&f.authority, &f.scope, "public_media", args);
        match &result {
            Ok(value) => std::fs::write(
                evidence.join(format!("{label}.receipt.json")),
                value.to_string(),
            )
            .unwrap(),
            Err(error) => std::fs::write(
                evidence.join(format!("{label}.failure.txt")),
                error.to_string(),
            )
            .unwrap(),
        }
        result.unwrap()
    };
    let transcript = call(captions, "captions");
    let bytes = std::fs::read(file(&f, "captions.json")).unwrap();
    let parsed: Value = serde_json::from_slice(&bytes).unwrap();
    assert!(!parsed["segments"].as_array().unwrap().is_empty());
    assert_eq!(transcript["value"]["kind"], "captions");
    assert_eq!(transcript["receipt"]["tool"], "public_media");
    std::fs::copy(file(&f, "captions.json"), evidence.join("captions.json")).unwrap();
    let csv = b"Item\ndragon\n";
    std::fs::write(file(&f, "items.csv"), csv).unwrap();
    registry.call(&f.authority,&f.scope,"item_batch",json!({"op":"create","batch":"media","path":"items.csv","expected_sha256":gents_local_mcp::digest(csv)})).unwrap();
    let lead=registry.call(&f.authority,&f.scope,"transcript_match",json!({"batch":"media","row_index":0,"path":"captions.json","expected_sha256":gents_local_mcp::digest(&bytes)})).unwrap();
    assert_eq!(lead["value"]["transcript_provenance_verified"], true);
    assert_eq!(lead["value"]["identity_verified"], false);
    std::fs::write(evidence.join("lead.receipt.json"), lead.to_string()).unwrap();
    assert!(registry
        .call(
            &f.authority,
            &f.actor("Outsider"),
            "capture_read",
            json!({"actor":"Worker","capture_id":transcript["value"]["capture_id"]})
        )
        .is_err());
    let video = call(download, "video");
    assert_eq!(video["value"]["complete_response"], true);
    std::fs::copy(file(&f, "source.mp4"), evidence.join("source.mp4")).unwrap();
    let probe = probe_download(&file(&f, "source.mp4"));
    assert!(probe["streams"]
        .as_array()
        .unwrap()
        .iter()
        .any(|stream| stream["codec_type"] == "video"));
    assert!(probe["streams"]
        .as_array()
        .unwrap()
        .iter()
        .any(|stream| stream["codec_type"] == "audio"));
    let duration: f64 = probe["format"]["duration"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((1.0..=300.0).contains(&duration));
    std::fs::write(evidence.join("ffprobe.json"), probe.to_string()).unwrap();
    std::fs::write(file(&f, "captions.json"), b"{\"segments\":[]}").unwrap();
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "capture_read",
            json!({"capture_id":transcript["value"]["capture_id"]})
        )
        .is_err());
    std::fs::write(evidence.join("passed.json"),json!({"passed":true,"current_caption_provenance":true,"changed_source_rejected":true,"independent_audio_and_video_decode":true,"caption_video_alignment_verified":false,"identity_verified":false,"model_calls":0,"provider_cost_usd":0}).to_string()).unwrap();
    println!("Retained public media trial: {}", evidence.display());
}

fn probe_download(path: &std::path::Path) -> serde_json::Value {
    let canonical = path.canonicalize().unwrap();
    let path = canonical.as_path();
    use std::{
        io::Read,
        os::unix::process::CommandExt,
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    let probe = std::fs::canonicalize("/opt/homebrew/bin/ffprobe").unwrap();
    let policy=format!("(version 1)(deny default)(allow sysctl-read)(allow mach-lookup)(allow file-read-metadata)(allow file-read* (literal \"/\") (subpath \"/System\") (subpath \"/usr/lib\") (subpath \"/opt/homebrew\") (subpath \"/private/var/db/dyld\") (literal \"/dev/null\") (literal {}))(allow process-exec (literal {}))(allow file-write* (literal \"/dev/null\"))",serde_json::to_string(path.to_str().unwrap()).unwrap(),serde_json::to_string(probe.to_str().unwrap()).unwrap());
    let mut child = Command::new("/usr/bin/sandbox-exec")
        .args(["-p", &policy])
        .arg(probe)
        .args([
            "-v",
            "error",
            "-protocol_whitelist",
            "file,pipe",
            "-show_entries",
            "format=duration:stream=codec_type,codec_name,width,height",
            "-of",
            "json",
        ])
        .arg(path)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .unwrap();
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("independent local decode deadline exceeded");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(
        status.success(),
        "independent confined decoder could not inspect the downloaded source"
    );
    let mut bytes = Vec::new();
    child
        .stdout
        .take()
        .unwrap()
        .take(64000)
        .read_to_end(&mut bytes)
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
#[ignore = "explicit bounded real public-network/browser trial; no models or account access"]
fn actual_public_page_capture_crop_and_inventory_provenance() {
    let f = support::Fixture::new();
    grant(&f);
    let registry = Registry::new();
    let workspace = file(&f, "inventory.csv");
    std::fs::create_dir_all(workspace.parent().unwrap()).unwrap();
    let csv = b"Item\nPlaying card\n";
    std::fs::write(workspace, csv).unwrap();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_owned();
    let evidence = root
        .join("data/public-browser-trials")
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&evidence).unwrap();
    let arguments =
        json!({"op":"page","url":"https://en.wikipedia.org/wiki/Playing_card","output":"page.png"});
    let crop_box = json!({"left":920,"top":280,"width":250,"height":190});
    let source_names = [
        "mcp/src/public_capture.rs",
        "mcp/src/registry_public_capture.rs",
        "mcp/src/functions/public_capture.rs",
        "mcp/src/client.rs",
        "mcp/src/service/mod.rs",
        "mcp/src/angular_check/browser_profile.mjs",
        "scripts/research-browser.mjs",
        "scripts/browser-public-http.mjs",
        "scripts/public-network.mjs",
        "config/public-network-policy.json",
        "package-lock.json",
    ];
    let sources = source_names
        .into_iter()
        .map(|name| {
            (
                name,
                gents_local_mcp::digest(&std::fs::read(root.join(name)).unwrap()),
            )
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    let criteria = json!({"scope":"actual public native MCP capture, not a CEO or exact-item trial","arguments":arguments,"crop_box":crop_box,"sources":sources,"test_binary_sha256":gents_local_mcp::digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"deadline_seconds":75,"minimum_loaded_images":1,"required_http_status":200,"identity_verified":false,"model_calls":0,"provider_cost_usd":0});
    std::fs::write(evidence.join("criteria.json"), criteria.to_string()).unwrap();
    let attempted = registry.call(&f.authority, &f.scope, "public_capture", arguments.clone());
    if let Err(error) = &attempted {
        std::fs::write(evidence.join("failure.txt"), error.to_string()).unwrap();
    }
    let captured = attempted.unwrap();
    std::fs::write(evidence.join("capture.json"), captured.to_string()).unwrap();
    std::fs::copy(file(&f, "page.png"), evidence.join("page.png")).unwrap();
    assert_eq!(captured["value"]["page_status"], 200);
    assert!(captured["value"]["images"]["loaded"].as_u64().unwrap() > 0);
    assert_eq!(captured["receipt"]["status"], "completed");
    let id = captured["value"]["capture_id"].clone();
    let read = json!({"capture_id":id});
    assert!(registry
        .call(&f.authority, &f.scope, "capture_read", read.clone())
        .is_ok());
    let shared = json!({"capture_id":id,"actor":"Worker"});
    assert!(registry
        .call(
            &f.authority,
            &f.actor("Reader"),
            "capture_read",
            shared.clone()
        )
        .is_ok());
    assert!(registry
        .call(&f.authority, &f.actor("Outsider"), "capture_read", shared)
        .is_err());
    let crop_args = json!({"op":"crop","path":"page.png","expected_sha256":captured["value"]["artifact"]["sha256"],"output":"crop.png","box":crop_box});
    let crop = registry
        .call(&f.authority, &f.scope, "image_asset", crop_args.clone())
        .unwrap();
    std::fs::copy(file(&f, "crop.png"), evidence.join("crop.png")).unwrap();
    registry.call(&f.authority,&f.scope,"item_batch",json!({"op":"create","batch":"trial","path":"inventory.csv","expected_sha256":gents_local_mcp::digest(csv)})).unwrap();
    let claim = registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"claim","batch":"trial"}),
        )
        .unwrap();
    let mut record = json!({"op":"record","batch":"trial","row_index":0,"token":claim["value"]["token"],"state":"candidate","note":"Infrastructure demonstration; this crop is not an independently verified item.","observed":{"Item":null},"evidence":[{"arguments":arguments,"value":captured["value"],"receipt":captured["receipt"]},{"arguments":crop_args,"value":crop["value"],"receipt":crop["receipt"]}]});
    let mut forged = record.clone();
    forged["evidence"][0]["value"]["url"] = json!("https://example.org/forged");
    assert!(registry
        .call(&f.authority, &f.scope, "item_batch", forged)
        .is_err());
    let recorded = registry
        .call(&f.authority, &f.scope, "item_batch", record.take())
        .unwrap();
    assert_eq!(recorded["value"]["source_provenance_verified"], true);
    assert_eq!(recorded["value"]["identity_verified"], false);
    assert_eq!(recorded["value"]["unobserved_attributes"], 1);
    std::fs::write(evidence.join("record.json"), recorded.to_string()).unwrap();
    std::fs::write(file(&f, "page.png"), b"changed after capture").unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "capture_read", read)
        .is_err());
    let history = registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"history","batch":"trial","row_index":0}),
        )
        .unwrap();
    assert_eq!(history["value"]["records"][0]["evidence_current"], false);
    std::fs::write(evidence.join("passed.json"),json!({"passed":true,"scoped_read_sharing":true,"forged_source_rejected":true,"mutated_pixels_rejected":true,"identity_verified":false}).to_string()).unwrap();
    println!("Retained native capture trial: {}", evidence.display());
}
