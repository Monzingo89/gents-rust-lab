mod support;
use gents_local_mcp::{governance, Registry};
use serde_json::json;

#[test]
fn contract_discovery_requires_its_own_and_target_current_actor_grants() {
    let f = support::Fixture::new();
    let registry = Registry::new();
    let args = json!({"name":"files"});
    assert!(registry
        .call(&f.authority, &f.scope, "tool_describe", args.clone())
        .is_err());
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let prior = policy.revision;
    policy.revision += 1;
    for access in [&mut policy.ceilings, &mut policy.grants] {
        access
            .get_mut("Worker")
            .unwrap()
            .tools
            .extend(["tool_describe".into(), "files:read".into()]);
        access
            .get_mut("Reader")
            .unwrap()
            .tools
            .insert("tool_describe".into());
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, prior).unwrap();
    let described = registry
        .call(&f.authority, &f.scope, "tool_describe", args.clone())
        .unwrap();
    let canonical = gents_local_mcp::skills::describe_capability("worker", "files").unwrap();
    for field in ["id", "contract", "input_schema", "contract_sha256"] {
        assert_eq!(described["value"][field], canonical[field]);
    }
    assert_eq!(
        described["value"]["granted_operations"],
        json!(["files:read"])
    );
    assert!(policy
        .authorize(
            "Worker",
            "files",
            &json!({"op":"write","path":"out","content":"no"})
        )
        .is_err());
    for denied in ["shell", "model_download", "unregistered"] {
        assert!(registry
            .call(
                &f.authority,
                &f.scope,
                "tool_describe",
                json!({"name":denied})
            )
            .is_err());
    }
    assert!(registry
        .call(
            &f.authority,
            &f.actor("Reader"),
            "tool_describe",
            args.clone()
        )
        .is_err());
    assert!(registry
        .call(
            &f.authority,
            &f.actor("Outsider"),
            "tool_describe",
            args.clone()
        )
        .is_err());
    assert!(registry
        .call(
            &f.authority,
            &f.scope,
            "tool_describe",
            json!({"name":"files","actor":"Reader"})
        )
        .is_err());
    let mut stale = f.scope.clone();
    stale.expected_revision = Some(policy.revision);
    let prior = policy.revision;
    policy.revision += 1;
    policy
        .grants
        .get_mut("Worker")
        .unwrap()
        .tools
        .remove("files:read");
    governance::save(&db, &f.scope.run.to_string(), &policy, prior).unwrap();
    assert!(registry
        .call(&f.authority, &stale, "tool_describe", args.clone())
        .is_err());
    assert!(registry
        .call(&f.authority, &f.scope, "tool_describe", args)
        .is_err());
}

#[tokio::test(flavor = "current_thread")]
async fn actual_stdio_returns_the_canonical_contract_and_bound_actor_receipt() {
    use std::sync::atomic::AtomicBool;
    let f = support::Fixture::new();
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let prior = policy.revision;
    policy.revision += 1;
    for access in [&mut policy.ceilings, &mut policy.grants] {
        access
            .get_mut("Worker")
            .unwrap()
            .tools
            .insert("tool_describe".into());
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, prior).unwrap();
    let folder = f.root.join("target/debug");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(
        env!("CARGO_BIN_EXE_gents-local-mcp"),
        folder.join("gents-local-mcp"),
    )
    .unwrap();
    let args = json!({"name":"integer_arithmetic"});
    let response = gents_local_mcp::client::invoke(
        &f.root,
        &f.scope,
        "tool_describe",
        &args,
        &AtomicBool::new(false),
    )
    .await
    .unwrap();
    let canonical =
        gents_local_mcp::skills::describe_capability("worker", "integer_arithmetic").unwrap();
    assert_eq!(response["ok"], true);
    for field in ["id", "contract", "input_schema", "contract_sha256"] {
        assert_eq!(response["result"][field], canonical[field]);
    }
    assert_eq!(response["mcp_receipt"]["actor"], "Worker");
    assert_eq!(response["mcp_receipt"]["tool"], "tool_describe");
    assert!(gents_local_mcp::client::invoke(
        &f.root,
        &f.scope,
        "tool_describe",
        &args,
        &AtomicBool::new(true)
    )
    .await
    .is_err());
}
