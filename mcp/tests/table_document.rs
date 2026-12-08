#![cfg(target_os = "macos")]
mod support;
use gents_local_mcp::{governance, Registry};
use serde_json::{json, Value};
fn grant(f: &support::Fixture, tools: &[&str]) {
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let previous = policy.revision;
    policy.revision += 1;
    for grants in [&mut policy.ceilings, &mut policy.grants] {
        grants
            .get_mut("Worker")
            .unwrap()
            .tools
            .extend(tools.iter().map(|s| s.to_string()));
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, previous).unwrap();
}
fn file(f: &support::Fixture, path: &str) -> std::path::PathBuf {
    f.root
        .join("data/companies/fixture/runs")
        .join(f.scope.run.to_string())
        .join("workspace")
        .join(path)
}
#[test]
fn actual_worker_reads_thousand_rows_with_stable_pagination_and_provenance() {
    let f = support::Fixture::new();
    grant(&f, &["table_document:read"]);
    std::fs::create_dir_all(file(&f, "input.csv").parent().unwrap()).unwrap();
    let mut csv = String::from("ID,Description,Variant\n");
    for i in 0..1000 {
        csv.push_str(&format!("{i:05},generic item,blue\n"));
    }
    std::fs::write(file(&f, "input.csv"), &csv).unwrap();
    let registry = Registry::new();
    let value = registry
        .call(
            &f.authority,
            &f.scope,
            "table_document",
            json!({"op":"read","path":"input.csv","offset":990,"limit":32}),
        )
        .unwrap()["value"]
        .clone();
    assert_eq!(value["total_rows"], 1000);
    assert_eq!(value["rows"][0]["ID"], "00990");
    assert_eq!(value["rows"].as_array().unwrap().len(), 10);
    assert_eq!(value["source_rows"][0], 992);
    assert!(value["next_offset"].is_null());
    assert_eq!(
        value["source_sha256"],
        gents_local_mcp::digest(csv.as_bytes())
    );
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "table_document",
            json!({"op":"read","path":"input.csv","expected_sha256":"0".repeat(64)})
        )
        .is_err());
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "table_document",
            json!({"op":"create","output":"forbidden.xlsx","columns":["ID"],"rows":[]})
        )
        .is_err());
    assert!(!file(&f, "forbidden.xlsx").exists());
}
#[test]
fn copy_on_write_xlsx_update_and_delete_preserve_source_and_distinguish_null() {
    let f = support::Fixture::new();
    grant(
        &f,
        &[
            "table_document:create",
            "table_document:read",
            "table_document:update_rows",
            "table_document:delete_rows",
        ],
    );
    let registry = Registry::new();
    let call = |args: Value| {
        registry
            .call(&f.authority, &f.scope, "table_document", args)
            .unwrap()["value"]
            .clone()
    };
    let created = call(
        json!({"op":"create","output":"input.xlsx","columns":["ID","Description"],"rows":[{"ID":"00001","Description":"literal"},{"ID":"00001","Description":"duplicate"},{"ID":"00003","Description":"=untrusted"}]}),
    );
    let original = std::fs::read(file(&f, "input.xlsx")).unwrap();
    let hash = created["artifact"]["sha256"].as_str().unwrap();
    call(
        json!({"op":"update_rows","path":"input.xlsx","expected_sha256":hash,"output":"updated.xlsx","changes":[{"row":0,"values":{"Description":null}}]}),
    );
    let updated = call(json!({"op":"read","path":"updated.xlsx"}));
    assert!(updated["rows"][0]["Description"].is_null());
    assert_eq!(updated["rows"][0]["ID"], "00001");
    assert_eq!(updated["rows"][1]["Description"], "duplicate");
    call(
        json!({"op":"delete_rows","path":"input.xlsx","expected_sha256":hash,"output":"filtered.csv","indices":[1]}),
    );
    let filtered = call(json!({"op":"read","path":"filtered.csv"}));
    assert_eq!(filtered["total_rows"], 2);
    assert_eq!(filtered["rows"][1]["ID"], "00003");
    assert_eq!(filtered["rows"][1]["Description"], "'=untrusted");
    assert_eq!(std::fs::read(file(&f, "input.xlsx")).unwrap(), original);
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "table_document",
            json!({"op":"create","output":"input.xlsx","columns":["ID"],"rows":[]})
        )
        .is_err());
    assert_eq!(std::fs::read(file(&f, "input.xlsx")).unwrap(), original);
}

#[test]
fn csv_sheet_rejection_explains_the_request_without_echoing_input_or_changing_source() {
    let f = support::Fixture::new();
    grant(&f, &["table_document:read"]);
    let path = file(&f, "input.csv");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let source = b"ID,Description\n00001,private-cell-sentinel\n";
    std::fs::write(&path, source).unwrap();
    let registry = Registry::new();
    let sha = gents_local_mcp::digest(source);
    let error = registry
        .call(
            &f.authority,
            &f.scope,
            "table_document",
            json!({"op":"read","path":"input.csv","expected_sha256":sha,"sheet":"private-sheet-sentinel"}),
        )
        .unwrap_err();
    let diagnostic = error.to_string();
    assert!(diagnostic.contains("CSV"));
    assert!(diagnostic.contains("omit sheet"));
    assert!(!diagnostic.contains("private-sheet-sentinel"));
    assert!(!diagnostic.contains("private-cell-sentinel"));
    assert_eq!(std::fs::read(&path).unwrap(), source);
    let value = registry
        .call(
            &f.authority,
            &f.scope,
            "table_document",
            json!({"op":"read","path":"input.csv","expected_sha256":sha}),
        )
        .unwrap()["value"]
        .clone();
    assert_eq!(value["rows"][0]["ID"], "00001");
    assert_eq!(value["source_sha256"], sha);
}
