//! SIMULATED replies test contracts/custody, never native model competence.
use super::*;

fn body() -> Value {
    let input = json!({"original_ask":"Summarize the retained source","supplied_context":(0..16).map(|n|(format!("key{n}"),format!("Owner context {n}"))).collect::<std::collections::BTreeMap<_,_>>(),"proposed_acceptance":["Preserve the owner criterion"],"constraints":["Use only supplied facts"]});
    let request = TaskRequest::from_input(serde_json::from_value(input).unwrap()).unwrap();
    json!({"task_request":request,"revision":1,"initial_planning":"adaptive","policy_installed":false,"tools_executed":false,"messages":[{"role":"user","kind":"requirements","message":"Summarize the retained source"},{"role":"user","message":"Clarification with exact\n  whitespace"},{"role":"user","kind":"planning_repair","message":"SIMULATED diagnostic, not owner facts"}],"source_inputs":[{"id":"retained","tool":"table_read_json","arguments":{"private":"RAW_ARGUMENT_SENTINEL"}}],"source_files":[],"owned_invocations":[],"planning_constraints":{"tool_ceiling":[]}})
}
fn proposal(ambiguity: &str) -> Value {
    json!({"input_readiness":{"status":if ambiguity=="essential_intent_missing"{"needs_owner"}else{"discover"},"required_inputs":["Identified retained source"],"justification":"SIMULATED availability assessment, not proof of access"},"domain":"general","task_type":"action","ambiguity":ambiguity,"difficulty":"unknown","evidence_required":true,"decomposition_useful":false,"work_shape":"atomic","subtasks":[],"relevant_literals":[],"environment_requirements":[],"assumptions":[],"essential_questions":if ambiguity=="essential_intent_missing"{vec!["Which retained source is intended?"]}else{vec![]},"routing_justification":"SIMULATED task analysis, not authority"})
}
fn reply(wire: &Value, proposal: &Value) -> Reply {
    serde_json::from_value(json!({"text":proposal.to_string(),"usage":{"input":10,"output":5,"cost_usd":0.0,"source":"SIMULATED"},"latency_ms":1,"local_execution":{"finish_reason":"stop","task_input_sha256":crate::context::task_fingerprint(&wire.to_string()),"backend_pid":1,"port":1,"dispatched_at_ms":1,"received_at_ms":2}})).unwrap()
}

#[test]
fn understanding_retains_all_original_context_and_real_clarifications_without_raw_inputs() {
    let body = body();
    let original = body.clone();
    let (typed, wire) = packet(&body, &json!({"hits":[]})).unwrap();
    assert_eq!(
        serde_json::to_value(&typed.input).unwrap(),
        body["task_request"]["input"]
    );
    assert_eq!(typed.task_id.to_string(), body["task_request"]["task_id"]);
    assert_eq!(typed.input.supplied_context.len(), 16);
    assert_eq!(
        wire["owner_context"]["clarifications"],
        json!(["Clarification with exact\n  whitespace"])
    );
    assert_eq!(
        wire["owner_context"]["planning_constraints"],
        body["planning_constraints"]
    );
    assert!(!wire.to_string().contains("RAW_ARGUMENT_SENTINEL"));
    assert!(!wire["owner_context"]
        .to_string()
        .contains("SIMULATED diagnostic"));
    assert!(wire["owner_context"].get("task_request").is_none());
    assert!(wire.get("tool_catalog").is_none());
    assert!(wire.get("actors").is_none());
    assert_eq!(body, original);
}

#[test]
fn validated_questions_wait_for_owner_without_fabricated_criteria_staffing_or_confirmation() {
    let mut state = body();
    let original = state["task_request"].clone();
    let (typed, wire) = packet(&state, &json!({"hits":[]})).unwrap();
    let response = reply(&wire, &proposal("essential_intent_missing"));
    let accepted = validate(&typed, &wire, &response).unwrap();
    let record = json!({"accepted_protocol":true,"proposal":accepted,"response":response,"call_id":"SIMULATED call","execution_authorized":false,"task_accepted":false});
    let model: Model = serde_json::from_value(
        json!({"provider":"local","model":"SIMULATED model","path":"models/missing.gguf"}),
    )
    .unwrap();
    assert!(!finish(&mut state, &model, &record).unwrap());
    assert_eq!(state["status"], "question");
    assert_eq!(
        state["proposal"]["question"],
        "Which retained source is intended?"
    );
    assert_eq!(state["proposal"]["assignments"], json!([]));
    assert_eq!(state["proposal"]["definition_of_done"], json!([]));
    assert_eq!(
        state["proposal"]["native_contracts"],
        json!({"sources":[],"artifacts":[]})
    );
    assert_eq!(state["task_request"], original);
    assert_eq!(state["policy_installed"], false);
    assert_eq!(state["tools_executed"], false);
    assert_eq!(
        state["messages"].as_array().unwrap().last().unwrap()["projection"],
        "validated_understanding_question"
    );
    assert_eq!(
        state["understanding"]["response"],
        serde_json::to_value(&response).unwrap()
    );
}

#[test]
fn clear_or_discoverable_analysis_never_becomes_a_plan_or_owner_fact() {
    for ambiguity in ["clear", "project_discovery"] {
        let mut state = body();
        let original = state.clone();
        let (typed, wire) = packet(&state, &json!({"hits":[]})).unwrap();
        let mut suggested = proposal(ambiguity);
        suggested["assumptions"] = json!(["SIMULATED hypothesis"]);
        let response = reply(&wire, &suggested);
        let accepted = validate(&typed, &wire, &response).unwrap();
        let record = json!({"accepted_protocol":true,"proposal":accepted,"response":response});
        let model: Model =
            serde_json::from_value(json!({"provider":"local","model":"SIMULATED model"})).unwrap();
        assert!(finish(&mut state, &model, &record).unwrap());
        assert!(state.get("proposal").is_none());
        assert_eq!(state["messages"], original["messages"]);
        assert_eq!(state["task_request"], original["task_request"]);
        assert_eq!(state["policy_installed"], false);
        assert_eq!(state["tools_executed"], false);
    }
}

#[test]
fn invalid_proposals_receipts_and_bindings_stay_rejected() {
    let state = body();
    let (typed, wire) = packet(&state, &json!({"hits":[]})).unwrap();
    let valid = reply(&wire, &proposal("clear"));
    let mut cases = vec![];
    let mut legacy = proposal("clear");
    legacy.as_object_mut().unwrap().remove("input_readiness");
    cases.push((reply(&wire, &legacy), "proposal_contract"));
    let mut changed = valid.clone();
    changed.text = "not JSON".into();
    cases.push((changed, "json_contract"));
    for (field, value) in [
        ("domain", json!("not-registered")),
        ("relevant_literals", json!(["Invented owner fact"])),
        ("essential_questions", json!(["Unnecessary question"])),
    ] {
        let mut raw = proposal("clear");
        raw[field] = value;
        cases.push((reply(&wire, &raw), "proposal_contract"));
    }
    let mut changed = valid.clone();
    changed.local_execution.as_mut().unwrap().task_input_sha256 = Some("a".repeat(64));
    cases.push((changed, "input_binding"));
    let mut changed = valid.clone();
    changed.local_execution.as_mut().unwrap().finish_reason = Some("length".into());
    cases.push((changed, "receipt_validation"));
    let mut changed = valid.clone();
    changed.usage.cost_usd = Some(1.0);
    cases.push((changed, "receipt_validation"));
    let mut changed = valid.clone();
    changed.usage.input = None;
    cases.push((changed, "receipt_validation"));
    for (reply, expected) in cases {
        assert_eq!(validate(&typed, &wire, &reply).unwrap_err(), expected);
    }
}

#[test]
fn clear_intent_with_missing_input_waits_for_owner() {
    let state = body();
    let (typed, wire) = packet(&state, &json!({"hits":[]})).unwrap();
    let mut raw = proposal("essential_intent_missing");
    raw["ambiguity"] = json!("clear");
    let accepted = validate(&typed, &wire, &reply(&wire, &raw)).unwrap();
    let projected = question(&accepted, &state).unwrap().unwrap();
    assert_eq!(projected["status"], "question");
    assert_eq!(projected["assignments"], json!([]));
    raw["essential_questions"] = json!([]);
    assert_eq!(
        validate(&typed, &wire, &reply(&wire, &raw)).unwrap_err(),
        "proposal_contract"
    );
}

#[test]
fn oversized_utf8_questions_fail_before_an_accepted_analysis_checkpoint() {
    let (typed, wire) = packet(&body(), &json!({"hits":[]})).unwrap();
    let mut raw = proposal("essential_intent_missing");
    raw["essential_questions"] = json!((0..4)
        .map(|n| format!("{} {n}?", "字".repeat(300)))
        .collect::<Vec<_>>());
    let parsed: analysis::Proposal = serde_json::from_value(raw.clone()).unwrap();
    parsed.validate_requirements(&typed).unwrap();
    assert_eq!(
        validate(&typed, &wire, &reply(&wire, &raw)).unwrap_err(),
        "proposal_contract"
    );
}

#[test]
fn abandoned_turn_cannot_admit_another_phase_or_overwrite_owner_recovery() {
    let root = std::env::temp_dir().join(format!("understanding-abandon-{}", Uuid::new_v4()));
    company::operation(
        &root,
        "fixture",
        "owner",
        &json!({"op":"register","name":"SIMULATED cancellation"}),
    )
    .unwrap();
    let id = Uuid::new_v4();
    let body = begin(&root, "fixture", "owner", id, &json!({"message":"Retain this exact objective","expected_revision":0,"initial_planning":"adaptive"})).unwrap();
    let db = super::super::db(&root, "fixture", "owner").unwrap();
    require_pending(&db, id, &body).unwrap();
    let recovered = abandon(
        &root,
        "fixture",
        "owner",
        id,
        &json!({"op":"abandon","expected_revision":1}),
    )
    .unwrap();
    assert!(require_pending(&db, id, &body).is_err());
    assert!(commit_turn(&root, "fixture", "owner", id, body, REPLY_TOKENS).is_err());
    assert_eq!(
        read(&root, "fixture", "owner", id).unwrap()["task_request"],
        recovered["task_request"]
    );
    let count: i64 = db.query_row("SELECT COUNT(*) FROM audit WHERE kind IN ('ceo_understanding_requested','ceo_inference_requested')", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 0);
    drop(db);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn only_received_non_cutoff_contract_failures_feed_the_existing_model_policy() {
    let root = std::env::temp_dir().join(format!("understanding-policy-{}", Uuid::new_v4()));
    company::operation(
        &root,
        "fixture",
        "owner",
        &json!({"op":"register","name":"SIMULATED policy observations"}),
    )
    .unwrap();
    let policy:crate::planning_models::Policy=serde_json::from_value(json!({"failures_before_next":2,"candidates":[{"id":"first","model":{"provider":"local","model":"SIMULATED model","path":"models/missing.gguf"},"sha256":"b".repeat(64),"minimum_memory_mib":512}]})).unwrap();
    let model = &policy.candidates[0].model;
    let db = super::super::db(&root, "fixture", "owner").unwrap();
    for kind in [
        "json_contract",
        "proposal_contract",
        "receipt_validation",
        "input_binding",
        "native_inference",
    ] {
        let mut state = body();
        let id = Uuid::new_v4();
        let (_, wire) = packet(&state, &json!({"hits":[]})).unwrap();
        let mut received = reply(&wire, &proposal("clear"));
        received.text = "[Rejected requirement analysis withheld]".into();
        let record = json!({"accepted_protocol":false,"failure_kind":kind,"response":received});
        state["planning_model_selection"] = json!({"policy_sha256":policy.digest().unwrap()});
        let frozen = state["task_request"].clone();
        assert!(!finish(&mut state, model, &record).unwrap());
        repair::audit(&db, id, "ceo_planning_completed", &state).unwrap();
        assert_eq!(
            policy.failures(&db, &id.to_string()).unwrap().0,
            usize::from(matches!(kind, "json_contract" | "proposal_contract"))
        );
        assert_eq!(state["task_request"], frozen);
        assert_eq!(state["tools_executed"], false);
    }
    drop(db);
    std::fs::remove_dir_all(root).unwrap();
}
