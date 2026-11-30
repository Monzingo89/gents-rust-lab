#![cfg(target_os = "macos")]
mod support;
use gents_local_mcp::{authority::SqliteAuthority, governance, Registry, Scope};
use serde_json::{json, Value};

fn setup(rows: usize) -> (support::Fixture, String) {
    let f = support::Fixture::new();
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    for permissions in [&mut policy.ceilings, &mut policy.grants] {
        for name in ["Worker", "Reader", "Outsider"] {
            permissions.get_mut(name).unwrap().tools.extend(
                [
                    "item_batch",
                    "item_export",
                    "transcript_match",
                    "image_asset",
                    "table_document",
                ]
                .map(str::to_owned),
            );
        }
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    let mut csv = String::from("ID,Name,Variant,Serial\n");
    for _ in 0..rows {
        csv.push_str("00001,Jordan Smith,blue,11/25\n");
    }
    let path = file(&f, "inventory.csv");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, &csv).unwrap();
    (f, gents_local_mcp::digest(csv.as_bytes()))
}
fn file(f: &support::Fixture, path: &str) -> std::path::PathBuf {
    f.root
        .join("data/companies/fixture/runs")
        .join(f.scope.run.to_string())
        .join("workspace")
        .join(path)
}
fn call(registry: &Registry, f: &support::Fixture, tool: &str, args: Value) -> Value {
    registry.call(&f.authority, &f.scope, tool, args).unwrap()["value"].clone()
}
fn create(registry: &Registry, f: &support::Fixture, sha: &str) -> Value {
    call(
        registry,
        f,
        "item_batch",
        json!({"op":"create","batch":"inventory","path":"inventory.csv","expected_sha256":sha}),
    )
}
fn claim(registry: &Registry, f: &support::Fixture) -> Value {
    call(
        registry,
        f,
        "item_batch",
        json!({"op":"claim","batch":"inventory"}),
    )
}
#[test]
fn batch_creator_can_release_another_actors_claim_without_having_claim_permission() {
    let (f, sha) = setup(1);
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    for permissions in [&mut policy.ceilings, &mut policy.grants] {
        let tools = &mut permissions.get_mut("Worker").unwrap().tools;
        tools.remove("item_batch");
        tools.extend(["item_batch:create".into(), "item_batch:release".into()]);
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    let registry = Registry::new();
    create(&registry, &f, &sha);
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"claim","batch":"inventory"})
        )
        .is_err());
    let reader = f.actor("Reader");
    let lease = registry
        .call(
            &f.authority,
            &reader,
            "item_batch",
            json!({"op":"claim","batch":"inventory","creator":"Worker"}),
        )
        .unwrap();
    assert_eq!(lease["value"]["claimed"], true);
    let released = call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"release","batch":"inventory","row_index":0,"token":lease["value"]["token"]}),
    );
    assert_eq!(released["state"], "pending");
    let record = json!({"op":"record","batch":"inventory","creator":"Worker","row_index":0,"token":lease["value"]["token"],"state":"unresolved","note":"Released fixture claim cannot be recorded","observed":{},"evidence":[]});
    assert!(registry
        .call(&f.authority, &reader, "item_batch", record)
        .is_err());
}
fn report(token: &Value, state: &str, evidence: Value, serial: &str) -> Value {
    json!({"op":"record","batch":"inventory","row_index":0,"token":token,"state":state,"note":"Fixture observation, not a real item search.","observed":{"ID":"00001","Name":"Jordan Smith","Variant":"blue","Serial":serial},"evidence":evidence,"source_url":"https://example.org/fixture"})
}
fn pixels(registry: &Registry, f: &support::Fixture) -> Value {
    let encoded="89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000b49444154789c636000020000050001a5f645400000000049454e44ae426082";
    std::fs::write(
        file(f, "source.png"),
        gents_local_mcp::service::document_worker::unhex(encoded).unwrap(),
    )
    .unwrap();
    let arguments = json!({"op":"inspect","path":"source.png"});
    let envelope = registry
        .call(&f.authority, &f.scope, "image_asset", arguments.clone())
        .unwrap();
    json!({"arguments":arguments,"value":envelope["value"],"receipt":envelope["receipt"]})
}

#[test]
fn thousand_rows_survive_reopen_with_sequential_claims_and_distinct_duplicate_ids() {
    let (f, sha) = setup(1000);
    let registry = Registry::new();
    assert_eq!(create(&registry, &f, &sha)["total_rows"], 1000);
    assert_eq!(create(&registry, &f, &sha)["reused_snapshot"], true);
    let first = claim(&registry, &f);
    assert_eq!(first["item"]["values"]["ID"], "00001");
    assert_eq!(first["item"]["source_row"], 2);
    let reopened = SqliteAuthority::new(f.root.clone()).unwrap();
    let resumed = Registry::new()
        .call(
            &reopened,
            &f.scope,
            "item_batch",
            json!({"op":"claim","batch":"inventory"}),
        )
        .unwrap()["value"]
        .clone();
    assert_eq!(resumed["token"], first["token"]);
    assert_eq!(resumed["resumed"], true);
    let reader = f.actor("Reader");
    let busy = registry
        .call(
            &f.authority,
            &reader,
            "item_batch",
            json!({"op":"claim","batch":"inventory","creator":"Worker"}),
        )
        .unwrap();
    assert_eq!(busy["value"]["busy"], true);
    assert!(busy["value"].get("token").is_none());
    call(
        &registry,
        &f,
        "item_batch",
        report(&first["token"], "unresolved", json!([]), "11/25"),
    );
    let second = claim(&registry, &f);
    assert_eq!(second["item"]["row_index"], 1);
    assert_ne!(second["item"]["item_id"], first["item"]["item_id"]);
    let page = call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"inspect","batch":"inventory","offset":990,"limit":32}),
    );
    assert_eq!(page["rows"].as_array().unwrap().len(), 10);
    assert!(page["next_offset"].is_null());
    assert_eq!(page["rows"][0]["source_row"], 992);
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"pause","batch":"inventory"}),
    );
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"claim","batch":"inventory"})
        )
        .is_err());
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"resume","batch":"inventory"}),
    );
    let fresh = claim(&registry, &f);
    assert_eq!(fresh["item"]["row_index"], 1);
    assert_ne!(fresh["token"], second["token"]);
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            report(&second["token"], "unresolved", json!([]), "11/25")
        )
        .is_err());
}

#[test]
fn actual_receipts_and_pixels_bind_candidates_without_waiving_serial_mismatches() {
    let (f, sha) = setup(2);
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let evidence = pixels(&registry, &f);
    let first = claim(&registry, &f);
    let mut forged = evidence.clone();
    forged["value"]["source_sha256"] = json!("0".repeat(64));
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            report(&first["token"], "candidate", json!([forged]), "11/25")
        )
        .is_err());
    let wrong = call(
        &registry,
        &f,
        "item_batch",
        report(
            &first["token"],
            "candidate",
            json!([evidence.clone()]),
            "12/25",
        ),
    );
    assert_eq!(wrong["state"], "unresolved");
    assert_eq!(wrong["different_attributes"], 1);
    assert_eq!(wrong["identity_verified"], false);
    assert_eq!(wrong["source_provenance_verified"], false);
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"retry","batch":"inventory","row_index":0}),
    );
    let second = claim(&registry, &f);
    let args = report(&second["token"], "candidate", json!([evidence]), "11/25");
    let value = call(&registry, &f, "item_batch", args.clone());
    assert_eq!(value["state"], "candidate");
    assert_eq!(value["identity_verified"], false);
    assert_eq!(
        call(&registry, &f, "item_batch", args.clone())["replayed_record"],
        true
    );
    let mut changed = args;
    changed["note"] = json!("A different observation cannot reuse a committed claim token.");
    assert!(registry
        .call(&f.authority, &f.scope, "item_batch", changed)
        .is_err());
    assert_eq!(
        f.db()
            .query_row("SELECT COUNT(*) FROM mcp_item_observations_v1", [], |r| r
                .get::<_, i64>(
                0
            ))
            .unwrap(),
        2
    );
    let page = call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"inspect","batch":"inventory"}),
    );
    assert_eq!(page["rows"][0]["latest"]["token"], second["token"]);
    let history = call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"history","batch":"inventory","row_index":0}),
    );
    assert_eq!(history["records"].as_array().unwrap().len(), 2);
    assert_eq!(history["records"][0]["observed"]["Serial"], "11/25");
    assert_eq!(history["records"][1]["observed"]["Serial"], "12/25");
    std::fs::write(file(&f, "source.png"), b"changed pixels").unwrap();
    let page = call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"inspect","batch":"inventory"}),
    );
    assert_eq!(page["rows"][0]["latest"]["evidence_current"], false);
    let exported = call(
        &registry,
        &f,
        "item_export",
        json!({"batch":"inventory","output":"results.xlsx"}),
    );
    let table = call(
        &registry,
        &f,
        "table_document",
        json!({"op":"read","path":"results.xlsx","expected_sha256":exported["artifact"]["sha256"]}),
    );
    assert_eq!(table["rows"][0]["state"], "stale_evidence");
    assert_eq!(table["rows"][0]["identity_verified"], false);
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_export",
            json!({"batch":"inventory","output":"inventory.csv"})
        )
        .is_err());
    assert_eq!(
        gents_local_mcp::digest(&std::fs::read(file(&f, "inventory.csv")).unwrap()),
        sha
    );
}

#[test]
fn waiting_human_blocks_progress_until_an_explicit_retry_and_cancel_is_terminal() {
    let (f, sha) = setup(2);
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let first = claim(&registry, &f);
    call(
        &registry,
        &f,
        "item_batch",
        report(&first["token"], "waiting_human", json!([]), "11/25"),
    );
    let waiting = claim(&registry, &f);
    assert_eq!(waiting["waiting_human"], true);
    assert_eq!(waiting["claimed"], false);
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"retry","batch":"inventory","row_index":0}),
    );
    assert_eq!(claim(&registry, &f)["item"]["row_index"], 0);
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"cancel","batch":"inventory"}),
    );
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"resume","batch":"inventory"})
        )
        .is_err());
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"claim","batch":"inventory"})
        )
        .is_err());
}

#[test]
fn source_epoch_actor_and_audit_failure_do_not_reuse_or_partially_commit_work() {
    let (f, sha) = setup(2);
    let registry = Registry::new();
    f.db().execute_batch("CREATE TRIGGER fail_item_audit BEFORE INSERT ON audit WHEN NEW.kind='mcp_tool_call' BEGIN SELECT RAISE(ABORT,'fixture audit failure');END;").unwrap();
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"create","batch":"inventory","path":"inventory.csv","expected_sha256":sha})
        )
        .is_err());
    assert_eq!(
        f.db()
            .query_row("SELECT COUNT(*) FROM mcp_item_batches_v1", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        f.db()
            .query_row("SELECT COUNT(*) FROM mcp_item_rows_v1", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
    f.db()
        .execute_batch("DROP TRIGGER fail_item_audit")
        .unwrap();
    create(&registry, &f, &sha);
    assert!(registry
        .call(
            &f.authority,
            &f.actor("Outsider"),
            "item_batch",
            json!({"op":"inspect","batch":"inventory","creator":"Worker"})
        )
        .is_err());
    let other = Scope {
        run: uuid::Uuid::new_v4(),
        ..f.scope.clone()
    };
    let db = f.db();
    let policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    db.execute(
        "INSERT INTO jobs(run_id,digest,approval,state) VALUES(?1,'frozen',?2,'approved')",
        rusqlite::params![
            other.run.to_string(),
            json!({"owner":other.owner,"sha256":"frozen","type":"local_operator_approval"})
                .to_string()
        ],
    )
    .unwrap();
    let mut other_policy = policy.clone();
    other_policy.revision = 1;
    governance::save(&db, &other.run.to_string(), &other_policy, 0).unwrap();
    assert!(registry
        .call(
            &f.authority,
            &other,
            "item_batch",
            json!({"op":"inspect","batch":"inventory"})
        )
        .is_err());
    std::fs::write(file(&f, "inventory.csv"), b"ID,Name\nchanged,changed\n").unwrap();
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"claim","batch":"inventory"})
        )
        .is_err());
    let mut policy = policy;
    let previous = policy.revision;
    policy.revision += 1;
    governance::save(&db, &f.scope.run.to_string(), &policy, previous).unwrap();
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"inspect","batch":"inventory"})
        )
        .is_err());
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM mcp_item_rows_v1", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        2
    );
}

#[test]
fn real_transcript_bytes_produce_timestamped_leads_for_the_actual_inventory_row() {
    let (f, sha) = setup(1);
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let transcript=json!({"segments":[{"start_ms":0,"end_ms":1000,"text":"unrelated introduction"},{"start_ms":10000,"end_ms":12000,"text":"Jordan Smit"},{"start_ms":12000,"end_ms":15000,"text":"blue finish 12 of 25"}]}).to_string();
    std::fs::write(file(&f, "transcript.json"), &transcript).unwrap();
    let args = json!({"batch":"inventory","row_index":0,"path":"transcript.json","expected_sha256":gents_local_mcp::digest(transcript.as_bytes()),"fields":["Name","Variant","Serial"]});
    let found = call(&registry, &f, "transcript_match", args.clone());
    assert_eq!(found["matches"][0]["start_ms"], 10000);
    assert_eq!(found["identity_verified"], false);
    assert_eq!(found["all_supplied_attributes_still_required"], true);
    assert_eq!(found["model_calls"], 0);
    assert_eq!(found["transcript_provenance_verified"], false);
    std::fs::write(file(&f, "transcript.json"), "{}").unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "transcript_match", args)
        .is_err());
}

#[test]
fn runtime_skills_are_discovered_only_after_assignment_and_install_no_tool_permission() {
    let (f, sha) = setup(1);
    let registry = Registry::new();
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let prior = policy.revision;
    policy.revision += 1;
    let ids = [
        "inventory-read",
        "inventory-write",
        "inventory-row-delete",
        "item-checkpoints",
    ];
    for access in [&mut policy.ceilings, &mut policy.grants] {
        for name in ["Worker", "Reader"] {
            let grant = access.get_mut(name).unwrap();
            grant.tools = ["skill_list".into(), "skill_read".into()].into();
            grant.skills = if name == "Worker" {
                ids.map(str::to_owned).into()
            } else {
                ["inventory-read".into()].into()
            };
        }
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, prior).unwrap();
    let skills = call(&registry, &f, "skill_list", json!({}));
    assert_eq!(skills["skills"].as_array().unwrap().len(), 4);
    let instructions = call(
        &registry,
        &f,
        "skill_read",
        json!({"id":"item-checkpoints"}),
    );
    assert!(instructions["instructions"]
        .as_str()
        .unwrap()
        .contains("CEO chooses models"));
    assert!(registry
        .call(
            &f.authority,
            &f.actor("Reader"),
            "skill_read",
            json!({"id":"item-checkpoints"})
        )
        .is_err());
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"create","batch":"inventory","path":"inventory.csv","expected_sha256":sha})
        )
        .is_err());
    assert!(gents_local_mcp::skills::for_phase("worker")
        .unwrap()
        .iter()
        .all(|skill| skill["domain"] != "item-research"));
}

fn stdio_claim(f: &support::Fixture) -> Value {
    use std::{
        io::Write,
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    struct Owned(std::process::Child);
    impl Drop for Owned {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut child = Owned(
        Command::new(env!("CARGO_BIN_EXE_gents-local-mcp"))
            .arg("--root")
            .arg(&f.root)
            .args([
                "--company",
                &f.scope.company,
                "--owner",
                &f.scope.owner,
                "--run",
                &f.scope.run.to_string(),
                "--actor",
                "Worker",
                "--phase",
                "worker",
            ])
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut input = child.0.stdin.take().unwrap();
    for request in [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":gents_local_mcp::protocol::VERSION}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"item_batch","arguments":{"op":"claim","batch":"inventory"}}}),
    ] {
        writeln!(input, "{request}").unwrap();
    }
    drop(input);
    let started = Instant::now();
    loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "native claim process deadline exceeded"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    use std::io::Read;
    let mut output = String::new();
    child
        .0
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut output)
        .unwrap();
    let response = output
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|value| value["id"] == 2)
        .unwrap();
    assert_eq!(response["result"]["isError"], false, "{response}");
    response["result"]["structuredContent"].clone()
}

#[test]
fn actual_native_process_exit_and_restart_resume_one_claim_without_executing_a_workflow() {
    let (f, sha) = setup(2);
    create(&Registry::new(), &f, &sha);
    let first = stdio_claim(&f);
    let second = stdio_claim(&f);
    assert_eq!(first["receipt"]["status"], "completed");
    assert_eq!(second["receipt"]["status"], "completed");
    assert_eq!(first["value"]["token"], second["value"]["token"]);
    assert_eq!(second["value"]["resumed"], true);
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM mcp_item_rows_v1 WHERE state='in_progress'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
    assert_eq!(
        f.db()
            .query_row("SELECT COUNT(*) FROM mcp_item_observations_v1", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap(),
        0
    );
}

#[test]
fn shared_input_does_not_implicitly_share_another_actors_observation_body() {
    let (f, sha) = setup(1);
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let reader = f.actor("Reader");
    let claimed = registry
        .call(
            &f.authority,
            &reader,
            "item_batch",
            json!({"op":"claim","batch":"inventory","creator":"Worker"}),
        )
        .unwrap()["value"]
        .clone();
    let mut args = report(&claimed["token"], "unresolved", json!([]), "11/25");
    args["creator"] = json!("Worker");
    args["note"] = json!("reader-private fixture observation");
    registry
        .call(&f.authority, &reader, "item_batch", args)
        .unwrap();
    let history = call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"history","batch":"inventory","row_index":0}),
    );
    assert!(history["records"].as_array().unwrap().is_empty());
    let own = registry
        .call(
            &f.authority,
            &reader,
            "item_batch",
            json!({"op":"history","batch":"inventory","creator":"Worker","row_index":0}),
        )
        .unwrap();
    assert_eq!(own["value"]["records"].as_array().unwrap().len(), 1);
    let page = call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"inspect","batch":"inventory"}),
    );
    assert!(page["rows"][0]["latest"].is_null());
    let retried = registry
        .call(
            &f.authority,
            &reader,
            "item_batch",
            json!({"op":"retry","batch":"inventory","creator":"Worker","row_index":0}),
        )
        .unwrap();
    assert_eq!(retried["value"]["state"], "pending");
}

#[test]
fn large_valid_item_can_be_retried_without_repeating_full_observations_in_the_claim_packet() {
    let (f, _) = setup(1);
    let registry = Registry::new();
    let values = [
        "alpha ".repeat(310),
        "beta ".repeat(370),
        "gamma ".repeat(310),
        "delta ".repeat(310),
    ];
    let source = format!("A,B,C,D\n{}\n", values.join(","));
    std::fs::write(file(&f, "inventory.csv"), &source).unwrap();
    create(&registry, &f, &gents_local_mcp::digest(source.as_bytes()));
    let first = claim(&registry, &f);
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"record","batch":"inventory","row_index":0,"token":first["token"],"state":"unresolved","note":"Large fixture","observed":{"A":values[0],"B":values[1],"C":values[2],"D":values[3]},"evidence":[]}),
    );
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"retry","batch":"inventory","row_index":0}),
    );
    let second = claim(&registry, &f);
    assert_eq!(second["item"]["row_index"], 0);
    assert!(second.to_string().len() < 14000);
    let history = call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"history","batch":"inventory","row_index":0}),
    );
    assert_eq!(history["records"][0]["observed"]["D"], values[3]);
}

#[test]
fn source_export_and_readback_use_the_same_case_insensitive_table_format_rule() {
    let (f, sha) = setup(1);
    let registry = Registry::new();
    // Distinct basenames also keep this fixture safe on case-insensitive disks.
    std::fs::copy(file(&f, "inventory.csv"), file(&f, "upper.CSV")).unwrap();
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"create","batch":"inventory","path":"upper.CSV","expected_sha256":sha}),
    );
    let exported = call(
        &registry,
        &f,
        "item_export",
        json!({"batch":"inventory","output":"results.XLSX"}),
    );
    let table = call(
        &registry,
        &f,
        "table_document",
        json!({"op":"read","path":"results.XLSX","expected_sha256":exported["artifact"]["sha256"]}),
    );
    assert_eq!(table["total_rows"], 1);
    assert_eq!(table["rows"][0]["source_sha256"], sha);
}

#[test]
fn actual_thousand_row_claim_intents_progress_and_export_without_inference() {
    let (f, sha) = setup(1000);
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let args = json!({"op":"claim","batch":"inventory"});
    let mut identities = std::collections::BTreeSet::new();
    for index in 0..1000 {
        let before = registry
            .item_claim_preconditions(&f.authority, &f.scope, &args)
            .unwrap();
        assert_eq!(before["target"]["row_index"], index);
        assert!(identities.insert(before["identity"].as_str().unwrap().to_owned()));
        assert_eq!(before["authority_granted"], false);
        assert_eq!(before["execution_established"], false);
        let lease = claim(&registry, &f);
        assert_eq!(lease["item"]["row_index"], index);
        assert_eq!(lease["item"]["values"]["ID"], "00001");
        let after = registry
            .item_claim_preconditions(&f.authority, &f.scope, &args)
            .unwrap();
        assert_eq!(before["identity"], after["identity"]);
        assert!(after.get("token").is_none());
        if index % 250 == 0 {
            let resumed = claim(&Registry::new(), &f);
            assert_eq!(resumed["token"], lease["token"]);
            assert_eq!(resumed["resumed"], true);
            assert_eq!(
                registry
                    .item_claim_preconditions(&f.authority, &f.scope, &args)
                    .unwrap()["identity"],
                before["identity"]
            );
        }
        let outcome = call(
            &registry,
            &f,
            "item_batch",
            json!({"op":"record","batch":"inventory",
            "row_index":index,"token":lease["token"],"state":"unresolved","observed":{},"evidence":[],
            "note":"Native sequential checkpoint fixture only; no external research or item identification was performed."}),
        );
        assert_eq!(outcome["state"], "unresolved");
        assert_eq!(outcome["identity_verified"], false);
    }
    let done = registry
        .item_claim_preconditions(&f.authority, &f.scope, &args)
        .unwrap();
    assert!(done["target"].is_null());
    assert_eq!(claim(&registry, &f)["claimed"], false);
    assert_eq!(
        registry
            .item_claim_preconditions(&f.authority, &f.scope, &args)
            .unwrap()["identity"],
        done["identity"]
    );
    for output in ["native-results.csv", "native-results.xlsx"] {
        let result = call(
            &registry,
            &f,
            "item_export",
            json!({"batch":"inventory","output":output}),
        );
        assert_eq!(result["total_rows"], 1000);
        let last = call(
            &registry,
            &f,
            "table_document",
            json!({"op":"read","path":output,
            "expected_sha256":result["artifact"]["sha256"],"offset":999,"limit":1}),
        );
        assert_eq!(last["total_rows"], 1000);
        assert_eq!(last["rows"][0]["source_sha256"], sha);
        assert_eq!(
            last["rows"][0]["source_row"],
            if output.ends_with(".csv") {
                json!("1001")
            } else {
                json!(1001)
            }
        );
        assert_eq!(last["rows"][0]["state"], "unresolved");
    }
    assert_eq!(
        gents_local_mcp::digest(&std::fs::read(file(&f, "inventory.csv")).unwrap()),
        sha
    );
    let observations: i64 = f
        .db()
        .query_row("SELECT COUNT(*) FROM mcp_item_observations_v1", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(observations, 1000);
}

#[test]
fn claim_observation_has_no_effects_and_requires_current_native_authority_and_integrity() {
    for mode in [
        "owner", "run", "actor", "epoch", "stopped", "revoked", "source", "row",
    ] {
        let (f, sha) = setup(1);
        let registry = Registry::new();
        create(&registry, &f, &sha);
        let args = json!({"op":"claim","batch":"inventory"});
        let db = f.db();
        let before: i64 = db
            .query_row("SELECT COUNT(*) FROM audit", [], |r| r.get(0))
            .unwrap();
        let positive = registry
            .item_claim_preconditions(&f.authority, &f.scope, &args)
            .unwrap();
        let after: i64 = db
            .query_row("SELECT COUNT(*) FROM audit", [], |r| r.get(0))
            .unwrap();
        assert_eq!(before, after, "{mode}");
        let untouched: (String, Option<String>, i64) = db
            .query_row(
                "SELECT state,lease_token,version FROM mcp_item_rows_v1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(untouched, ("pending".into(), None, 0), "{mode}");
        assert_eq!(
            positive["arguments_sha256"],
            gents_local_mcp::digest(args.to_string().as_bytes())
        );
        let mut scope = f.scope.clone();
        match mode {
            "owner" => scope.owner = "other-owner".into(),
            "run" => scope.run = uuid::Uuid::new_v4(),
            "actor" => scope.actor = "Outsider".into(),
            "epoch" => scope.expected_revision = Some(999),
            "stopped" => {
                db.execute("UPDATE jobs SET state='cancelled'", []).unwrap();
            }
            "revoked" => {
                let mut policy = governance::load(&db, &scope.run.to_string())
                    .unwrap()
                    .unwrap();
                let prior = policy.revision;
                policy.revision += 1;
                policy
                    .grants
                    .get_mut("Worker")
                    .unwrap()
                    .tools
                    .remove("item_batch");
                governance::save(&db, &scope.run.to_string(), &policy, prior).unwrap();
            }
            "source" => std::fs::write(file(&f, "inventory.csv"), "ID\nchanged\n").unwrap(),
            "row" => {
                db.execute("UPDATE mcp_item_rows_v1 SET data_json=data_json || ' '", [])
                    .unwrap();
            }
            _ => unreachable!(),
        }
        assert!(
            registry
                .item_claim_preconditions(&f.authority, &scope, &args)
                .is_err(),
            "{mode}"
        );
        assert!(
            registry
                .call(&f.authority, &scope, "item_batch", args)
                .is_err(),
            "{mode}"
        );
        let state: String = db
            .query_row("SELECT state FROM mcp_item_rows_v1", [], |r| r.get(0))
            .unwrap();
        assert_eq!(state, "pending", "{mode}");
    }
}

#[test]
fn native_claim_intents_change_after_release_human_retry_and_pause_without_transferring_leases() {
    let (f, sha) = setup(2);
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let args = json!({"op":"claim","batch":"inventory"});
    let first = registry
        .item_claim_preconditions(&f.authority, &f.scope, &args)
        .unwrap();
    let lease = claim(&registry, &f);
    let reader = f.actor("Reader");
    let reader_args = json!({"op":"claim","batch":"inventory","creator":"Worker"});
    let busy = registry
        .item_claim_preconditions(&f.authority, &reader, &reader_args)
        .unwrap();
    assert_ne!(first["identity"], busy["identity"]);
    assert_eq!(
        registry
            .call(&f.authority, &reader, "item_batch", reader_args.clone())
            .unwrap()["value"]["busy"],
        true
    );
    assert_eq!(
        registry
            .item_claim_preconditions(&f.authority, &reader, &reader_args)
            .unwrap()["identity"],
        busy["identity"]
    );
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"release","batch":"inventory","row_index":0,"token":lease["token"]}),
    );
    let released = registry
        .item_claim_preconditions(&f.authority, &f.scope, &args)
        .unwrap();
    assert_ne!(released["identity"], first["identity"]);
    let second = claim(&registry, &f);
    assert_ne!(second["token"], lease["token"]);
    assert_eq!(
        registry
            .item_claim_preconditions(&f.authority, &f.scope, &args)
            .unwrap()["identity"],
        released["identity"]
    );
    call(
        &registry,
        &f,
        "item_batch",
        report(&second["token"], "waiting_human", json!([]), "11/25"),
    );
    let waiting = registry
        .item_claim_preconditions(&f.authority, &f.scope, &args)
        .unwrap();
    assert_ne!(waiting["identity"], released["identity"]);
    assert_eq!(claim(&registry, &f)["waiting_human"], true);
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"retry","batch":"inventory","row_index":0}),
    );
    let retried = registry
        .item_claim_preconditions(&f.authority, &f.scope, &args)
        .unwrap();
    assert_ne!(retried["identity"], waiting["identity"]);
    let resumed = claim(&registry, &f);
    assert_eq!(
        registry
            .item_claim_preconditions(&f.authority, &f.scope, &args)
            .unwrap()["identity"],
        retried["identity"]
    );
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"pause","batch":"inventory"}),
    );
    assert!(registry
        .item_claim_preconditions(&f.authority, &f.scope, &args)
        .is_err());
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"resume","batch":"inventory"}),
    );
    let unpaused = registry
        .item_claim_preconditions(&f.authority, &f.scope, &args)
        .unwrap();
    assert_ne!(unpaused["identity"], retried["identity"]);
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            report(&resumed["token"], "unresolved", json!([]), "11/25")
        )
        .is_err());
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"cancel","batch":"inventory"}),
    );
    assert!(registry
        .item_claim_preconditions(&f.authority, &f.scope, &args)
        .is_err());
}

#[test]
fn claim_observation_needs_claim_permission_without_implicitly_granting_inspection() {
    let (f, sha) = setup(1);
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let prior = policy.revision;
    policy.revision += 1;
    for access in [&mut policy.ceilings, &mut policy.grants] {
        let tools = &mut access.get_mut("Worker").unwrap().tools;
        tools.remove("item_batch");
        tools.extend(["item_batch:create".into(), "item_batch:claim".into()]);
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, prior).unwrap();
    let registry = Registry::new();
    create(&registry, &f, &sha);
    assert!(registry
        .item_claim_preconditions(
            &f.authority,
            &f.scope,
            &json!({"op":"claim","batch":"inventory"})
        )
        .is_ok());
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"inspect","batch":"inventory"})
        )
        .is_err());
    assert!(registry
        .item_claim_preconditions(
            &f.authority,
            &f.scope,
            &json!({"op":"inspect","batch":"inventory"})
        )
        .is_err());
}

#[test]
fn claim_identity_binds_both_registered_phases_without_changing_phase_permissions() {
    let (f, sha) = setup(1);
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let args = json!({"op":"claim","batch":"inventory"});
    let worker = registry
        .item_claim_preconditions(&f.authority, &f.scope, &args)
        .unwrap();
    let mut planner = f.scope.clone();
    planner.phase = gents_local_mcp::Phase::Planner;
    let observed = registry
        .item_claim_preconditions(&f.authority, &planner, &args)
        .unwrap();
    assert_ne!(observed["identity"], worker["identity"]);
    let lease = registry
        .call(&f.authority, &planner, "item_batch", args.clone())
        .unwrap();
    assert_eq!(lease["receipt"]["phase"], "planner");
    assert_eq!(
        registry
            .item_claim_preconditions(&f.authority, &planner, &args)
            .unwrap()["identity"],
        observed["identity"]
    );
    assert_eq!(
        registry
            .item_claim_preconditions(&f.authority, &f.scope, &args)
            .unwrap()["identity"],
        worker["identity"]
    );
}

#[test]
fn current_owned_claim_preserves_large_values_without_claiming_or_auditing_again() {
    let (f, _) = setup(1);
    let registry = Registry::new();
    let attribute = "actual native source attribute ".repeat(80);
    let source = format!("A,B,C\n{attribute},{attribute},{attribute}\n");
    std::fs::write(file(&f, "inventory.csv"), &source).unwrap();
    let sha = gents_local_mcp::digest(source.as_bytes());
    create(&registry, &f, &sha);
    let args = json!({"op":"claim","batch":"inventory"});
    let absent = registry
        .current_item_claim(&f.authority, &f.scope, &args)
        .unwrap();
    assert_eq!(absent["active"], false);
    assert!(absent.get("token").is_none());
    let lease = claim(&registry, &f);
    let db = f.db();
    let before: (i64, i64) = db
        .query_row(
            "SELECT (SELECT COUNT(*) FROM audit),version FROM mcp_item_rows_v1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let context = registry
        .current_item_claim(&f.authority, &f.scope, &args)
        .unwrap();
    assert_eq!(context["active"], true);
    assert_eq!(context["token"], lease["token"]);
    assert_eq!(context["item"]["values"]["A"], attribute);
    assert_eq!(context["item"]["values"]["B"], attribute);
    assert_eq!(context["item"]["values"]["C"], attribute);
    assert_eq!(context["source_sha256"], sha);
    assert_eq!(context["authority_granted"], false);
    assert_eq!(context["execution_established"], false);
    assert!(
        context.to_string().len() > 4000
            && context.to_string().len() <= gents_local_mcp::item_research::CLAIM_CONTEXT_LIMIT
    );
    let after: (i64, i64) = db
        .query_row(
            "SELECT (SELECT COUNT(*) FROM audit),version FROM mcp_item_rows_v1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(before, after);
    let reader = registry
        .current_item_claim(
            &f.authority,
            &f.actor("Reader"),
            &json!({"op":"claim","batch":"inventory","creator":"Worker"}),
        )
        .unwrap();
    assert_eq!(reader["active"], false);
    assert!(reader.get("token").is_none());
    assert!(reader.get("item").is_none());
    assert!(registry
        .current_item_claim(
            &f.authority,
            &f.actor("Outsider"),
            &json!({"op":"claim","batch":"inventory","creator":"Worker"})
        )
        .is_err());
}

#[test]
fn current_claim_refresh_obeys_new_tokens_and_withholds_closed_or_paused_rows() {
    let (f, sha) = setup(1);
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let args = json!({"op":"claim","batch":"inventory"});
    let first = claim(&registry, &f);
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"release","batch":"inventory","row_index":0,"token":first["token"]}),
    );
    assert_eq!(
        registry
            .current_item_claim(&f.authority, &f.scope, &args)
            .unwrap()["active"],
        false
    );
    let second = claim(&registry, &f);
    assert_ne!(second["token"], first["token"]);
    let current = registry
        .current_item_claim(&f.authority, &f.scope, &args)
        .unwrap();
    assert_eq!(current["token"], second["token"]);
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            report(&first["token"], "unresolved", json!([]), "11/25")
        )
        .is_err());
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"pause","batch":"inventory"}),
    );
    assert_eq!(
        registry
            .current_item_claim(&f.authority, &f.scope, &args)
            .unwrap()["active"],
        false
    );
    call(
        &registry,
        &f,
        "item_batch",
        json!({"op":"resume","batch":"inventory"}),
    );
    assert_eq!(
        registry
            .current_item_claim(&f.authority, &f.scope, &args)
            .unwrap()["active"],
        false
    );
    let third = claim(&registry, &f);
    call(
        &registry,
        &f,
        "item_batch",
        report(&third["token"], "unresolved", json!([]), "11/25"),
    );
    std::fs::write(file(&f, "inventory.csv"), "Changed after completion\n").unwrap();
    let closed = registry
        .current_item_claim(&f.authority, &f.scope, &args)
        .unwrap();
    assert_eq!(closed["active"], false);
    assert!(closed.get("token").is_none());
}

#[test]
fn current_claim_reads_require_live_authority_source_and_row_integrity() {
    for mode in [
        "owner", "run", "epoch", "stopped", "revoked", "source", "row",
    ] {
        let (f, sha) = setup(1);
        let registry = Registry::new();
        create(&registry, &f, &sha);
        claim(&registry, &f);
        let args = json!({"op":"claim","batch":"inventory"});
        assert_eq!(
            registry
                .current_item_claim(&f.authority, &f.scope, &args)
                .unwrap()["active"],
            true
        );
        let mut scope = f.scope.clone();
        let db = f.db();
        match mode {
            "owner" => scope.owner = "other-owner".into(),
            "run" => scope.run = uuid::Uuid::new_v4(),
            "epoch" => scope.expected_revision = Some(999),
            "stopped" => {
                db.execute("UPDATE jobs SET state='cancelled'", []).unwrap();
            }
            "revoked" => {
                let mut policy = governance::load(&db, &scope.run.to_string())
                    .unwrap()
                    .unwrap();
                let old = policy.revision;
                policy.revision += 1;
                policy
                    .grants
                    .get_mut("Worker")
                    .unwrap()
                    .tools
                    .remove("item_batch");
                governance::save(&db, &scope.run.to_string(), &policy, old).unwrap();
            }
            "source" => std::fs::write(file(&f, "inventory.csv"), "Changed while held\n").unwrap(),
            "row" => {
                db.execute("UPDATE mcp_item_rows_v1 SET data_json=data_json || ' '", [])
                    .unwrap();
            }
            _ => unreachable!(),
        }
        assert!(
            registry
                .current_item_claim(&f.authority, &scope, &args)
                .is_err(),
            "{mode}"
        );
    }
}

#[test]
fn current_owned_read_uses_claim_grant_without_adding_inspection_or_another_operation() {
    let (f, sha) = setup(1);
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    for grants in [&mut policy.ceilings, &mut policy.grants] {
        let tools = &mut grants.get_mut("Worker").unwrap().tools;
        tools.remove("item_batch");
        tools.extend(["item_batch:create".into(), "item_batch:claim".into()]);
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let lease = claim(&registry, &f);
    let args = json!({"op":"claim","batch":"inventory"});
    assert_eq!(
        registry
            .current_item_claim(&f.authority, &f.scope, &args)
            .unwrap()["token"],
        lease["token"]
    );
    let inspect = json!({"op":"inspect","batch":"inventory"});
    assert!(registry
        .call(&f.authority, &f.scope, "item_batch", inspect.clone())
        .is_err());
    assert!(registry
        .current_item_claim(&f.authority, &f.scope, &inspect)
        .is_err());
}

#[test]
fn missing_batch_explains_creator_without_selecting_another_namespace_or_claiming() {
    let (f, sha) = setup(1);
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let reader = f.actor("Reader");
    let db = f.db();
    let audit_before: i64 = db
        .query_row("SELECT COUNT(*) FROM audit", [], |row| row.get(0))
        .unwrap();
    for args in [
        json!({"op":"claim","batch":"inventory"}),
        json!({"op":"claim","batch":"inventory","creator":"Reader"}),
        json!({"op":"claim","batch":"absent","creator":"Worker"}),
    ] {
        let error = registry
            .item_claim_preconditions(&f.authority, &reader, &args)
            .unwrap_err();
        assert!(error.to_string().contains("original importer"));
        assert!(error
            .to_string()
            .contains("existing native batch and creator"));
        assert!(error.to_string().len() <= 300);
        let cause = error
            .downcast_ref::<gents_local_mcp::repository::RepositoryError>()
            .unwrap();
        assert_eq!(cause.kind, gents_local_mcp::repository::ErrorKind::NotFound);
    }
    let audit_after: i64 = db
        .query_row("SELECT COUNT(*) FROM audit", [], |row| row.get(0))
        .unwrap();
    assert_eq!(audit_after, audit_before);
    let leases: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM mcp_item_rows_v1 WHERE state='in_progress'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(leases, 0);
    let claimed = registry
        .call(
            &f.authority,
            &reader,
            "item_batch",
            json!({"op":"claim","batch":"inventory","creator":"Worker"}),
        )
        .unwrap();
    assert_eq!(claimed["value"]["creator"], "Worker");
    let holder: String = db
        .query_row("SELECT lease_actor FROM mcp_item_rows_v1", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(holder, "Reader");
}

#[test]
fn batch_namespace_hint_does_not_replace_authorization_or_database_diagnostics() {
    let (f, sha) = setup(1);
    let registry = Registry::new();
    create(&registry, &f, &sha);
    let args = json!({"op":"claim","batch":"inventory","creator":"Worker"});
    let denied = registry
        .item_claim_preconditions(&f.authority, &f.actor("Outsider"), &args)
        .unwrap_err();
    assert_eq!(
        denied.to_string(),
        "inventory is not shared with this actor"
    );
    assert!(denied
        .downcast_ref::<gents_local_mcp::repository::RepositoryError>()
        .is_none());

    f.db()
        .execute("UPDATE mcp_item_batches_v1 SET epoch='invalid'", [])
        .unwrap();
    let invalid = registry
        .item_claim_preconditions(&f.authority, &f.scope, &args)
        .unwrap_err();
    assert!(!invalid.to_string().contains("original importer"));
    let cause = invalid
        .downcast_ref::<gents_local_mcp::repository::RepositoryError>()
        .unwrap();
    assert_eq!(cause.kind, gents_local_mcp::repository::ErrorKind::Decode);
}
