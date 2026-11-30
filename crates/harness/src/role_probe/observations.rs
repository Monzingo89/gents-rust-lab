//! Read-only projection of the existing host benchmark registry. No admission.
use crate::{model_pins::ModelPins, provider::Model, Agent};
use anyhow::{ensure, Context, Result};
use gents_local_mcp::{service::integrity, workspace::Workspace};
use serde_json::{json, Value};
use std::{collections::BTreeSet, path::Path};

pub const SCOPE: &str = "Current pin-bound observations of two fixed synthetic role-readiness cases only. Not held-out task qualification, a universal capability, a comparable speed ranking, current device fit, tool authority or production admission. Different runtime profiles remain different. Unavailable, historical and failed observations are not passes.";

fn read_json(workspace: &dyn Workspace, path: &str) -> Result<(Value, String)> {
    let bytes = workspace.read_bytes_complete(path, 256 * 1024)?;
    Ok((serde_json::from_slice(&bytes)?, integrity::digest(&bytes)))
}

fn checked_calls(role: &super::Role, pin: &Value, receipt: &Value) -> Result<Value> {
    super::validate_readiness(&role.id, pin, receipt)?;
    let recorded: Model = serde_json::from_value(receipt["model"].clone())?;
    recorded.validate()?;
    let calls = receipt["calls"].as_array().context("probe calls missing")?;
    let mut identities = BTreeSet::new();
    let mut input_tokens = 0u64;
    let mut output_tokens = 0u64;
    let mut latency_ms = 0u64;
    let mut resident_kib = None;
    for (case, call) in role.cases.iter().zip(calls) {
        let reply: crate::provider::Reply = serde_json::from_value(call["reply"].clone())?;
        crate::coordination::validate_receipt(&reply)?;
        let packet = super::packet(&role.id, &case.input)?;
        let expected = crate::company_factory::digest(&packet)?;
        let native = reply
            .local_execution
            .as_ref()
            .context("native receipt missing")?;
        ensure!(
            call["accepted"] == true
                && call["packet_sha256"] == expected
                && native.task_input_sha256.as_deref() == Some(expected.as_str())
                && recorded.context_tokens.is_some()
                && native.observed_context_tokens == recorded.context_tokens.map(|n| n as usize)
                && native.dispatched_at_ms > 0
                && identities.insert((
                    native.backend_pid,
                    native.port,
                    native.dispatched_at_ms,
                    native.received_at_ms
                )),
            "benchmark native receipt is not bound to its distinct original case"
        );
        input_tokens = input_tokens
            .checked_add(reply.usage.input.context("input usage missing")?)
            .context("input usage overflow")?;
        output_tokens = output_tokens
            .checked_add(reply.usage.output.context("output usage missing")?)
            .context("output usage overflow")?;
        latency_ms = latency_ms
            .checked_add(reply.latency_ms)
            .context("benchmark latency overflow")?;
        resident_kib = resident_kib.max(native.resident_kib);
    }
    Ok(
        json!({"cases":calls.len(),"input_tokens":input_tokens,"output_tokens":output_tokens,"total_reply_latency_ms":latency_ms,"largest_resident_kib_sample":resident_kib,"provider_cost_usd":0,"scope":"Recorded reply samples only, not peak/GPU memory, current fit, end-to-end task time or throughput qualification."}),
    )
}

fn observe(
    root: &Path,
    workspace: &dyn Workspace,
    rows: &[Value],
    roster: &[Value],
    model: &Model,
) -> Value {
    if model.provider != "local" || model.adapter.is_some() {
        return json!({"status":"unavailable","reason":"no_matching_native_base_profile"});
    }
    let matching = roster
        .iter()
        .filter(|pin| pin["path"].as_str() == model.path.as_deref())
        .collect::<Vec<_>>();
    let [pin] = matching.as_slice() else {
        return json!({"status":"unavailable","reason":"model_not_in_readiness_roster"});
    };
    let matching = rows
        .iter()
        .filter(|row| row["id"] == pin["id"])
        .collect::<Vec<_>>();
    let [row] = matching.as_slice() else {
        return json!({"status":"unavailable","reason":"readiness_entry_missing_or_ambiguous"});
    };
    if row["ready"] != true {
        return json!({"status":"unavailable","reason":"latest_index_entry_not_ready","role":pin["id"]});
    }
    let checked = (|| -> Result<(super::Role, Value, String)> {
        ensure!(
            row["weight_sha256"] == pin["sha256"] && row["publisher"] == pin["publisher"],
            "indexed identity changed"
        );
        let role = super::roles()?
            .into_iter()
            .find(|r| pin["id"] == r.id)
            .context("registered role missing")?;
        let evidence = Path::new(row["evidence"].as_str().context("receipt path missing")?);
        let relative = evidence
            .strip_prefix(root.join("data"))?
            .to_str()
            .context("non-UTF8 receipt path")?;
        ensure!(
            relative.starts_with("companies/role-probes/runs/")
                && relative.ends_with("/workspace/role-probe.json"),
            "not a host role probe receipt"
        );
        let (receipt, hash) = read_json(workspace, relative)?;
        ensure!(row["evidence_sha256"] == hash, "receipt identity changed");
        Ok((role, receipt, hash))
    })();
    let (role, receipt, hash) = match checked {
        Ok(value) => value,
        Err(_) => {
            return json!({"status":"unavailable","reason":"readiness_source_or_contract_invalid","role":pin["id"]})
        }
    };
    let measurements = match checked_calls(&role, pin, &receipt) {
        Ok(value) => value,
        Err(_) => {
            return json!({"status":"unavailable","reason":"readiness_case_binding_or_usage_invalid","role":role.id,"evidence_sha256":hash})
        }
    };
    let recorded: Model = match serde_json::from_value(receipt["model"].clone()) {
        Ok(model) => model,
        Err(_) => {
            return json!({"status":"unavailable","reason":"recorded_runtime_profile_invalid","role":role.id})
        }
    };
    let same_profile = model.context_tokens == recorded.context_tokens
        && model.local_reasoning_tokens == recorded.local_reasoning_tokens
        && model.local_final_tokens == recorded.local_final_tokens;
    json!({"status":"recorded_role_readiness","role":role.id,"task_description":role.instruction,"model_sha256":pin["sha256"],"role_contract_sha256":receipt["role_contract_sha256"],"evidence_sha256":hash,"model_settings_match":same_profile,"recorded_context_tokens":recorded.context_tokens,"configured_context_tokens":model.context_tokens,"measurements":measurements,"production_qualified":false})
}

/// The caller owns the configured roster and existing shared pin service.
/// Only compiled synthetic-probe contracts are projected; no task corpus is read.
pub async fn for_actors(root: &Path, actors: &[Agent], pins: &ModelPins) -> Value {
    let roster: Value = match serde_json::from_str(include_str!(
        "../../../../config/enterprise-model-roster.json"
    )) {
        Ok(value) => value,
        Err(_) => {
            return json!({"version":1,"available":false,"reason":"readiness_roster_invalid","actors":[],"scope":SCOPE,"execution_authorized":false})
        }
    };
    let projected = project(root, actors, roster["models"].as_array().unwrap());
    let (mut result, index_sha256) = match projected {
        Ok(value) => value,
        Err(_) => {
            return json!({"version":1,"available":false,"reason":"readiness_registry_unavailable_or_invalid","actors":[],"scope":SCOPE,"execution_authorized":false})
        }
    };
    // Confined readers have been dropped before asynchronous pin verification.
    for (actor, item) in actors.iter().zip(result.iter_mut()) {
        for (phase, model) in [("planner", &actor.planner), ("worker", &actor.worker)] {
            if item[phase]["status"] == "recorded_role_readiness"
                && pins
                    .verify(root, model, item[phase]["model_sha256"].as_str(), None, "")
                    .await
                    .is_err()
            {
                item[phase] = json!({"status":"unavailable","reason":"current_weight_pin_invalid"});
            }
        }
    }
    json!({"version":1,"available":true,"index_sha256":index_sha256,"actors":result,"scope":SCOPE,"execution_authorized":false})
}

fn project(root: &Path, actors: &[Agent], roster: &[Value]) -> Result<(Vec<Value>, String)> {
    let workspace = gents_local_mcp::workspace::open(&root.join("data"), false)?;
    let (index, index_sha256) =
        read_json(workspace.as_ref(), "model-registry/readiness-index.json")?;
    ensure!(
        index["version"] == 1
            && index["models"]
                .as_array()
                .is_some_and(|rows| rows.len() <= 64),
        "unsupported readiness index"
    );
    let mut result = Vec::new();
    for actor in actors {
        let mut item = json!({"id":actor.id});
        for (phase, model) in [("planner", &actor.planner), ("worker", &actor.worker)] {
            item[phase] = observe(
                root,
                workspace.as_ref(),
                index["models"].as_array().unwrap(),
                roster,
                model,
            );
        }
        result.push(item);
    }
    Ok((result, index_sha256))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        root: std::path::PathBuf,
        actor: Agent,
        pin: Value,
        role: super::super::Role,
        receipt: Value,
        row: Value,
    }
    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir()
                .canonicalize()
                .unwrap()
                .join(format!("model-observations-{}", uuid::Uuid::new_v4()));
            let relative = "companies/role-probes/runs/unit/workspace/role-probe.json";
            let path = root.join("data").join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let model = json!({"provider":"local","model":"SIMULATED model","path":"models/unit.gguf","context_tokens":8192});
            let actor: Agent = serde_json::from_value(json!({"id":"Unit actor","assignment":"SIMULATED metadata only","planner":model,"worker":model})).unwrap();
            let role = super::super::roles()
                .unwrap()
                .into_iter()
                .find(|role| role.id == "policy")
                .unwrap();
            let pin = json!({"id":"policy","sha256":"a".repeat(64),"publisher":"SIMULATED model","path":"models/unit.gguf"});
            let calls = role.cases.iter().enumerate().map(|(index, case)| {
                let packet = super::super::packet(&role.id, &case.input).unwrap();
                let hash = crate::company_factory::digest(&packet).unwrap();
                json!({"accepted":true,"case_id":case.input["case_id"],"source_sha256":crate::company_factory::digest(&case.input).unwrap(),"packet_sha256":hash,
                "reply":{"text":case.expected.to_string(),"latency_ms":5,"usage":{"input":12,"output":8,"cost_usd":0,"source":"SIMULATED UNIT RECEIPT"},"local_execution":{"backend_pid":1,"port":1,"dispatched_at_ms":1+index as u64,"received_at_ms":2+index as u64,"finish_reason":"stop","task_input_sha256":hash,"observed_context_tokens":8192,"resident_kib":100}}})
            }).collect::<Vec<_>>();
            let receipt = json!({"id":"policy","passed":true,"passed_cases":2,"total_cases":2,"role_contract_sha256":super::super::contract_sha256(&role).unwrap(),"weight_sha256":pin["sha256"],"model":model,"calls":calls});
            let row = json!({"id":"policy","publisher":pin["publisher"],"weight_sha256":pin["sha256"],"ready":true,"evidence":path,"evidence_sha256":integrity::digest(receipt.to_string().as_bytes())});
            let fixture = Self {
                root,
                actor,
                pin,
                role,
                receipt,
                row,
            };
            fixture.save();
            fixture
        }
        fn save(&self) {
            let evidence = self
                .root
                .join("data/companies/role-probes/runs/unit/workspace/role-probe.json");
            std::fs::write(evidence, self.receipt.to_string()).unwrap();
            let index = self.root.join("data/model-registry/readiness-index.json");
            std::fs::create_dir_all(index.parent().unwrap()).unwrap();
            std::fs::write(index, json!({"version":1,"models":[self.row]}).to_string()).unwrap();
        }
        fn view(&self) -> Value {
            let (items, _) = project(
                &self.root,
                std::slice::from_ref(&self.actor),
                std::slice::from_ref(&self.pin),
            )
            .unwrap();
            items[0]["worker"].clone()
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.root).unwrap();
        }
    }

    #[test]
    fn synthetic_fixture_checks_case_binding_and_does_not_certify_a_task() {
        let fixture = Fixture::new();
        let view = fixture.view();
        assert_eq!(view["status"], "recorded_role_readiness");
        assert_eq!(view["model_settings_match"], true);
        assert_eq!(view["measurements"]["cases"], 2);
        assert_eq!(view["measurements"]["input_tokens"], 24);
        assert_eq!(view["measurements"]["output_tokens"], 16);
        assert_eq!(view["production_qualified"], false);
        assert!(!view.to_string().contains("SIMULATED UNIT RECEIPT"));
        assert_eq!(view["task_description"], fixture.role.instruction);
        assert!(!view.to_string().contains("policy-one"));
        assert!(!view.to_string().contains(fixture.root.to_str().unwrap()));
        let measured = checked_calls(&fixture.role, &fixture.pin, &fixture.receipt).unwrap();
        assert_eq!(measured["largest_resident_kib_sample"], 100);
        for (pointer, value) in [
            (
                "/calls/0/reply/local_execution/task_input_sha256",
                json!("b".repeat(64)),
            ),
            ("/calls/0/packet_sha256", json!("b".repeat(64))),
            (
                "/calls/0/reply/local_execution/finish_reason",
                json!("length"),
            ),
            ("/calls/0/reply/local_execution/dispatched_at_ms", json!(0)),
            (
                "/calls/0/reply/local_execution/observed_context_tokens",
                json!(4096),
            ),
            ("/calls/0/accepted", json!(false)),
            ("/calls/0/reply/usage/cost_usd", json!(0.01)),
            ("/calls/0/reply/usage/input", Value::Null),
            ("/calls/0/reply/text", json!("{\"claimed_pass\":true}")),
        ] {
            let mut bad = fixture.receipt.clone();
            *bad.pointer_mut(pointer).unwrap() = value;
            assert!(
                checked_calls(&fixture.role, &fixture.pin, &bad).is_err(),
                "{pointer}"
            );
        }
        let mut copied = fixture.receipt.clone();
        copied["calls"][1]["reply"]["local_execution"]["dispatched_at_ms"] = json!(1);
        copied["calls"][1]["reply"]["local_execution"]["received_at_ms"] = json!(2);
        assert!(checked_calls(&fixture.role, &fixture.pin, &copied).is_err());
    }

    #[test]
    fn absent_historical_negative_and_changed_profiles_stay_distinct() {
        let mut fixture = Fixture::new();
        fixture.actor.worker.context_tokens = Some(4096);
        assert_eq!(fixture.view()["model_settings_match"], false);
        fixture.row["ready"] = json!(false);
        fixture.save();
        assert_eq!(fixture.view()["reason"], "latest_index_entry_not_ready");
        fixture.row["ready"] = json!(true);
        fixture.receipt["calls"][0]["reply"]["local_execution"] =
            json!({"fixture":"historical fields only"});
        fixture.row["evidence_sha256"] =
            json!(integrity::digest(fixture.receipt.to_string().as_bytes()));
        fixture.save();
        assert_eq!(
            fixture.view()["reason"],
            "readiness_case_binding_or_usage_invalid"
        );
        fixture.actor.worker.path = Some("models/other.gguf".into());
        assert_eq!(fixture.view()["reason"], "model_not_in_readiness_roster");
        fixture.actor.worker.path = Some("models/unit.gguf".into());
        std::fs::write(
            fixture
                .root
                .join("data/model-registry/readiness-index.json"),
            json!({"version":1,"models":[fixture.row,fixture.row]}).to_string(),
        )
        .unwrap();
        assert_eq!(
            fixture.view()["reason"],
            "readiness_entry_missing_or_ambiguous"
        );
    }

    #[test]
    fn changed_evidence_outside_paths_and_symlinks_never_supply_observations() {
        let mut fixture = Fixture::new();
        let original = fixture.receipt.clone();
        fixture.receipt["untrusted_extra"] = json!("PRIVATE_INPUT_MUST_NOT_APPEAR");
        fixture.save();
        let view = fixture.view();
        assert_eq!(view["reason"], "readiness_source_or_contract_invalid");
        assert!(!view.to_string().contains("PRIVATE_INPUT_MUST_NOT_APPEAR"));
        fixture.receipt = original;
        fixture.row["evidence"] = json!("/tmp/outside-role-probe.json");
        fixture.save();
        assert_eq!(
            fixture.view()["reason"],
            "readiness_source_or_contract_invalid"
        );
        #[cfg(unix)]
        {
            let inside = fixture
                .root
                .join("data/companies/role-probes/runs/link/workspace/role-probe.json");
            std::fs::create_dir_all(inside.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(
                fixture
                    .root
                    .join("data/model-registry/readiness-index.json"),
                &inside,
            )
            .unwrap();
            fixture.row["evidence"] = json!(inside);
            fixture.save();
            assert_eq!(
                fixture.view()["reason"],
                "readiness_source_or_contract_invalid"
            );
        }
    }

    #[tokio::test]
    async fn production_view_handles_a_missing_registry_without_creating_or_loading_anything() {
        let root = std::env::temp_dir().join(format!("absent-registry-{}", uuid::Uuid::new_v4()));
        let value = for_actors(&root, &[], &ModelPins::default()).await;
        assert_eq!(value["available"], false);
        assert_eq!(value["execution_authorized"], false);
        assert!(!root.exists());
    }

    #[tokio::test]
    async fn production_view_rechecks_current_weight_bytes_before_exposing_measurements() {
        let mut fixture = Fixture::new();
        let roster: Value = serde_json::from_str(include_str!(
            "../../../../config/enterprise-model-roster.json"
        ))
        .unwrap();
        fixture.pin = roster["models"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == "policy")
            .unwrap()
            .clone();
        fixture.actor.worker.path = Some(fixture.pin["path"].as_str().unwrap().into());
        fixture.actor.worker.model = fixture.pin["publisher"].as_str().unwrap().into();
        fixture.receipt["model"] = serde_json::to_value(&fixture.actor.worker).unwrap();
        fixture.receipt["weight_sha256"] = fixture.pin["sha256"].clone();
        fixture.row["publisher"] = fixture.pin["publisher"].clone();
        fixture.row["weight_sha256"] = fixture.pin["sha256"].clone();
        fixture.row["evidence_sha256"] =
            json!(integrity::digest(fixture.receipt.to_string().as_bytes()));
        fixture.save();
        let weight = fixture
            .root
            .join(fixture.actor.worker.path.as_ref().unwrap());
        std::fs::create_dir_all(weight.parent().unwrap()).unwrap();
        std::fs::write(
            weight,
            b"SIMULATED bytes, deliberately not the pinned real model",
        )
        .unwrap();
        let value = for_actors(
            &fixture.root,
            std::slice::from_ref(&fixture.actor),
            &ModelPins::default(),
        )
        .await;
        assert_eq!(
            value["actors"][0]["worker"]["reason"],
            "current_weight_pin_invalid"
        );
        assert!(value["actors"][0]["worker"].get("measurements").is_none());
        assert_eq!(value["execution_authorized"], false);
    }
}
