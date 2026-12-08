//! Bounded public context views. Durable requests and frozen requirements stay intact.
use serde_json::{json, Value};

/// Preserve complete bounded native file pages as structured evidence. A raw
/// JSON string prefix can cut the source mid-line and hide its next offset.
/// Small receipt-linked artifacts and bounded document reads keep their original
/// receipt; these remain historical context, not current authority.
/// Other large tool payloads retain the existing journal/excerpt behavior.
pub fn journal_view(record: &Value, journal: &str) -> Value {
    let result = &record["result"]["result"];
    let complete_page = record["action"] == "files"
        && record["arguments"]["op"] == "read"
        && record["result"]["ok"] == true
        && result["text"].as_str().is_some_and(|text| {
            text.len() <= 8192 && result["bytes"].as_u64() == Some(text.len() as u64)
        });
    let summary = record.to_string();
    let complete_claim = record["action"] == "item_batch"
        && record["arguments"]["op"] == "claim"
        && result["claimed"] == true
        && result["token"].is_string()
        && result.to_string().len() <= 14000
        && matching_result_receipt(record);
    if complete_page
        || complete_claim
        || bounded_document_read(record)
        || summary.len() <= 4000
        || summary.len() <= 8192 && artifact_result(record)
    {
        let mut view = record.clone();
        view["full_result"] = json!(journal);
        return view;
    }
    journal_excerpt(record, journal, &summary)
}

fn journal_excerpt(record: &Value, journal: &str, summary: &str) -> Value {
    let mut view = json!({"actor":record["actor"],"ceo_stage":record["ceo_stage"],"step":record["step"],
        "action":record["action"],"arguments":record["arguments"],"result":{"ok":record["result"]["ok"]},
        "capability_revision":record["capability_revision"],"verification_identity":record["verification_identity"],
        "result_excerpt":summary.chars().take(3500).collect::<String>(),"full_result":journal});
    if let Some(identity) = record
        .get("item_claim_identity")
        .filter(|value| value.is_string())
    {
        view["item_claim_identity"] = identity.clone();
    }
    view
}

fn bounded_document_read(record: &Value) -> bool {
    let output = &record["result"]["result"];
    record["action"] == "table_document"
        && record["arguments"]["op"] == "read"
        && matching_result_receipt(record)
        && output["source_path"] == record["arguments"]["path"]
        && output["source_path"]
            .as_str()
            .is_some_and(gents_local_mcp::workspace_path::is_safe_relative_path)
        && output["source_sha256"]
            .as_str()
            .is_some_and(gents_local_mcp::service::integrity::is_sha256)
        && (output["sheet"].is_null() || output["sheet"].is_string())
        && output.to_string().len() <= 16000
}

fn compact_optional_native_history(packet: &mut Value) {
    let Some(rows) = packet
        .get_mut("recent_evidence")
        .and_then(Value::as_array_mut)
    else {
        return;
    };
    for record in rows {
        let summary = record.to_string();
        if matches!(
            (
                record["action"].as_str(),
                record["arguments"]["op"].as_str()
            ),
            (Some("item_batch"), Some("claim")) | (Some("table_document"), Some("read"))
        ) && record.get("result_excerpt").is_none()
            && summary.len() > 4000
        {
            let journal = record["full_result"].as_str().unwrap_or("").to_owned();
            *record = journal_excerpt(record, &journal, &summary);
        }
    }
}

fn artifact_result(record: &Value) -> bool {
    let output = &record["result"]["result"];
    let artifact = &output["artifact"];
    matching_result_receipt(record)
        && artifact["path"]
            .as_str()
            .is_some_and(gents_local_mcp::workspace_path::is_safe_relative_path)
        && artifact["sha256"]
            .as_str()
            .is_some_and(gents_local_mcp::service::integrity::is_sha256)
}

fn matching_result_receipt(record: &Value) -> bool {
    let result = &record["result"];
    let output = &result["result"];
    let receipt = &result["mcp_receipt"];
    result["ok"] == true
        && record["actor"].is_string()
        && record["action"].is_string()
        && receipt["actor"] == record["actor"]
        && receipt["tool"] == record["action"]
        && receipt["phase"] == "worker"
        && receipt["status"] == "completed"
        && receipt["policy_revision"].as_u64().is_some_and(|r| r > 0)
        && receipt["arguments_sha256"]
            == gents_local_mcp::digest(record["arguments"].to_string().as_bytes())
        && receipt["result_sha256"] == gents_local_mcp::digest(output.to_string().as_bytes())
}

/// Invocation history supplies bounded lookup arguments, never current lease
/// authority. The native service must freshly admit and read the owned row.
pub fn attach_current_claim(
    packet: &mut Value,
    history: &[Value],
    policy: &crate::governance::Policy,
    registry: &gents_local_mcp::Registry,
    authority: &dyn gents_local_mcp::authority::Authority,
    scope: &gents_local_mcp::Scope,
) -> anyhow::Result<()> {
    use anyhow::{ensure, Context};
    packet
        .as_object_mut()
        .context("worker packet must be an object")?
        .remove("current_inventory_claim");
    // Keep durable native receipts for host lookup, while optional model
    // history retains its existing excerpt bound. Only the fresh owned read
    // below supplies additional required row data.
    compact_optional_native_history(packet);
    ensure!(
        scope.expected_revision == Some(policy.revision),
        "current claim lookup requires the admitted epoch"
    );
    let Some(grant) = policy.grants.get(&scope.actor) else {
        return Ok(());
    };
    let mut seen = std::collections::BTreeSet::new();
    for record in history.iter().rev() {
        let args = &record["arguments"];
        if record["actor"] != scope.actor
            || record["action"] != "item_batch"
            || args["op"] != "claim"
            || record["result"]["mcp_receipt"]["policy_revision"] != policy.revision
            || !grant.permits("item_batch", args)
        {
            continue;
        }
        let key = json!([
            args["batch"],
            args["creator"].as_str().unwrap_or(&scope.actor)
        ])
        .to_string();
        if seen.contains(&key)
            || !matching_result_receipt(record)
            || record["result"]["result"]["claimed"] != true
        {
            continue;
        }
        if seen.len() == 8 {
            break;
        }
        seen.insert(key);
        let current = registry
            .current_item_claim(authority, scope, args)
            .context("Current inventory row context unavailable; inference not dispatched")?;
        if current["active"] != true {
            continue;
        }
        ensure!(
            current["actor"] == scope.actor
                && current["phase"] == "worker"
                && current["policy_revision"] == policy.revision
                && current["item"]["state"] == "in_progress"
                && current["item"]["claimed_by"] == scope.actor,
            "native current claim scope changed"
        );
        ensure!(
            packet
                .get("evidence_policy_revision")
                .is_none_or(|v| *v == policy.revision),
            "current claim evidence epoch conflict"
        );
        packet["evidence_policy_revision"] = json!(policy.revision);
        packet["current_inventory_claim"] = current;
        break;
    }
    Ok(())
}

/// Keep bounded file identities outside optional conversation history. These
/// are historical receipt projections, not canonical receipts or current file
/// reads. Every consumer still needs current native access and integrity checks.
/// The caller authorizes the frozen stage handoffs before constructing context.
pub fn artifact_observations(
    history: &[Value],
    completed: &[Value],
    actor: &str,
    policy: &crate::governance::Policy,
) -> Vec<Value> {
    let Some(grant) = policy.grants.get(actor) else {
        return Vec::new();
    };
    let mut seen = std::collections::HashSet::new();
    let mut bytes = 2;
    history
        .iter()
        .rev()
        .filter_map(|record| {
            let producer = record["actor"].as_str()?;
            let output = &record["result"]["result"];
            let receipt = &record["result"]["mcp_receipt"];
            if !matching_result_receipt(record)
                || receipt["policy_revision"] != policy.revision
                || producer != actor
                    && !(grant.memory_from.contains(producer)
                        && completed.iter().any(|stage| {
                            stage["actor"] == producer
                                && stage["accepted"] == true
                                && stage["policy_revision"] == policy.revision
                        }))
            {
                return None;
            }
            let document_read = bounded_document_read(record);
            let (path, hash) = if document_read {
                (&output["source_path"], &output["source_sha256"])
            } else if artifact_result(record) {
                (&output["artifact"]["path"], &output["artifact"]["sha256"])
            } else if record["action"] == "image_asset" && record["arguments"]["op"] == "inspect" {
                (&output["source_path"], &output["source_sha256"])
            } else {
                return None;
            };
            let path = path.as_str()?;
            let hash = hash.as_str()?;
            if !gents_local_mcp::workspace_path::is_safe_relative_path(path)
                || !gents_local_mcp::service::integrity::is_sha256(hash)
                || !seen.insert((producer.to_owned(), path.to_owned()))
            {
                return None;
            }
            let mut view = json!({"path":path,"sha256":hash,"source_actor":producer,
            "tool":record["action"],"step":record["step"],"policy_revision":policy.revision,
            "source_result_sha256":receipt["result_sha256"]});
            if document_read {
                view["kind"] = json!("document_source");
                view["sheet"] = output["sheet"].clone();
            }
            if record["action"] == "public_capture"
                && output["source_tool"] == "public_capture"
                && matches!(
                    output["kind"].as_str(),
                    Some("page_screenshot" | "video_frame")
                )
                && output["capture_id"].as_str().is_some_and(|id| {
                    uuid::Uuid::parse_str(id).is_ok_and(|parsed| parsed.to_string() == id)
                })
            {
                view["capture_id"] = output["capture_id"].clone();
                view["kind"] = output["kind"].clone();
            }
            let size = view.to_string().len() + 1;
            if bytes + size > 4096 {
                return None;
            }
            bytes += size;
            Some(view)
        })
        .take(8)
        .collect()
}

pub fn attach_artifact_observations(
    packet: &mut Value,
    history: &[Value],
    completed: &[Value],
    actor: &str,
    policy: &crate::governance::Policy,
) {
    let observations = artifact_observations(history, completed, actor, policy);
    if !observations.is_empty() {
        packet["artifact_observations"] = json!(observations);
        packet["artifact_observation_scope"] = json!("Historical file identities projected from matching native result receipts, newest per actor/path. Not current reads, canonical receipts or identity approval. Resolve through current native access and integrity checks; never use a memory-contract or receipt hash as the file hash. document_source identifies the original read input and reported sheet, never a new batch/output.");
    }
    compact_optional_native_history(packet);
}

/// A stage handoff keeps the original receipt; its value may be omitted.
/// A bounded artifact locator is historical context, not a replacement result
/// or evidence of current access. Native consumers must resolve it afresh.
pub fn handoff_result(record: &Value) -> Value {
    let value = &record["result"]["result"];
    let omitted = value.to_string().len() > 2048;
    let mut view = json!({"step":record["step"],"tool":record["action"],"receipt":record["result"]["mcp_receipt"],
        "value":if omitted {json!({"omitted":true,"reason":"Payload exceeds handoff budget; inspect an authorized retained workspace artifact"})} else {value.clone()}});
    if omitted && artifact_result(record) {
        let mut artifact =
            json!({"path":value["artifact"]["path"],"sha256":value["artifact"]["sha256"]});
        if let Some(bytes) = value["artifact"]["bytes"].as_u64() {
            artifact["bytes"] = json!(bytes);
        }
        let mut reference = json!({"artifact":artifact,"source_actor":record["actor"],
            "source_result_sha256":record["result"]["mcp_receipt"]["result_sha256"],
            "scope":"Historical locator only. The original receipt covers the full retained result, not this projection. Resolve through current native access and integrity checks."});
        let capture_kind = matches!(
            (record["action"].as_str(), value["kind"].as_str()),
            (
                Some("public_capture"),
                Some("page_screenshot" | "video_frame")
            ) | (Some("public_media"), Some("captions" | "media_download"))
        );
        if capture_kind
            && value["source_tool"] == record["action"]
            && value["capture_id"].as_str().is_some_and(|id| {
                uuid::Uuid::parse_str(id).is_ok_and(|parsed| parsed.to_string() == id)
            })
        {
            for key in ["capture_id", "source_tool", "kind"] {
                reference[key] = value[key].clone();
            }
        }
        if reference.to_string().len() <= 2048 {
            view["artifact_reference"] = reference;
        }
    }
    view
}

pub fn deduplicate_goals(packet: &mut Value) {
    for (duplicate, primary) in [
        ("original_goal", "task"),
        ("original_definition_of_done", "criteria"),
    ] {
        if packet.get(duplicate).is_some()
            && packet.get(primary).is_some()
            && packet[duplicate] == packet[primary]
        {
            packet.as_object_mut().unwrap().remove(duplicate);
            packet["goal_aliases"][duplicate] = json!(format!("/{primary}"));
        }
    }
}

/// Recovery's old catalog may repeat the runtime's exact compiled description.
/// Remove only equal description strings, retaining unknown/augmented entries
/// and every task, request and observation. Caller selects this host protocol.
pub fn deduplicate_catalog(packet: &mut Value, capabilities: &[Value]) {
    let Some(catalog) = packet
        .get_mut("tool_catalog")
        .and_then(Value::as_object_mut)
    else {
        return;
    };
    let before = catalog.len();
    catalog.retain(|name, description| {
        !description.is_string()
            || !capabilities.iter().any(|capability| {
                capability["id"] == name.as_str() && capability["contract"] == *description
            })
    });
    if catalog.len() != before {
        packet["tool_catalog_reference"] = json!("Matching compiled descriptions are supplied through runtime role_capabilities and exact tool_describe retrieval. Remaining catalog entries are retained metadata, not execution authority.");
    }
}

pub fn blocked_request(proposal: &Value) -> Value {
    let mut args = proposal["arguments"].clone();
    let mut redacted = false;
    if let Some(content) = args["content"].as_str().filter(|text| text.len() > 256) {
        let hash = gents_local_mcp::digest(content.as_bytes());
        let bytes = content.len();
        let fields = args.as_object_mut().unwrap();
        fields.remove("content");
        fields.insert("content_sha256".into(), json!(hash));
        fields.insert("content_bytes".into(), json!(bytes));
        redacted = true;
    }
    let mut view = json!({"action":proposal["action"],"arguments":args});
    if redacted {
        view["arguments_sha256"] = json!(gents_local_mcp::digest(
            proposal["arguments"].to_string().as_bytes()
        ));
        view["non_executable_summary"] = json!(true);
    }
    view
}

/// Rejected source-bound calls are feedback for their exact prior identity,
/// never a path-wide blacklist that would prevent checking repaired bytes.
pub fn stateful_rejections(history: &[Value], stage: Option<u64>) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    history.iter().rev().filter_map(|item| {
        let proposal=item.get("rejected_proposal")?;
        let (field,identity,scope)=if let Some(identity)=proposal["verification_identity"].as_str() {
            ("verification_identity",identity,"Rejected for this source/program identity and these arguments only. Changed source bytes or a distinct read page must be evaluated afresh; grants and native guards still apply.")
        } else {
            ("item_claim_identity",proposal["item_claim_identity"].as_str()?,"Rejected for this native sequential claim identity only. A changed row or lease version requires fresh native observation; identical arguments alone do not identify a repeated claim. No permission, external-action replay or completed row is established.")
        };
        if stage.is_some_and(|s|proposal["ceo_stage"].as_u64()!=Some(s)) {return None;}
        let mut view=blocked_request(proposal);
        view[field]=json!(identity);
        view["actor"]=proposal["actor"].clone();
        view["scope"]=json!(scope);
        seen.insert(view.to_string()).then_some(view)
    }).take(8).collect()
}

/// Current, explicitly read Python source pages are required task material,
/// rather than optional conversation history. Do not read new files here.
pub fn source_pages(history: &[Value], diagnostics: &Value, actor: &str) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    let mut bytes = 0;
    history
        .iter()
        .rev()
        .filter_map(|item| {
            let result = &item["result"]["result"];
            let path = item["arguments"]["path"].as_str()?;
            let text = result["text"].as_str()?;
            if item["actor"] != actor
                || item["action"] != "files"
                || item["arguments"]["op"] != "read"
                || item["result"]["ok"] != true
                || text.len() > 8192
                || result["bytes"].as_u64() != Some(text.len() as u64)
                || !diagnostics.as_array()?.iter().any(|view| {
                    view["current_source_available"] == true
                        && view["policy_revision"]
                            == item["result"]["mcp_receipt"]["policy_revision"]
                        && view["current_source_custody"][path]["source_sha256"].is_string()
                        && view["current_source_custody"][path]["source_sha256"] == result["sha256"]
                })
                || !seen.insert(json!([path, result["offset_bytes"], result["sha256"]]).to_string())
                || bytes + text.len() > 16384
            {
                return None;
            }
            bytes += text.len();
            Some(item.clone())
        })
        .take(8)
        .collect()
}

/// Governed assignments already receive granted capabilities and current native
/// completion facts. Do not duplicate legacy catalogs/activity indexes.
/// Both callers authorize the current frozen handoffs before construction.
/// Preserve their existing projection outside optional history in either mode.
pub fn compact_assignment_context(packet: &mut Value, completed: &[Value]) {
    packet["accepted_prior_stages"] = crate::ceo_team::handoff_view(completed);
    let fields = packet.as_object_mut().unwrap();
    fields.remove("tool_catalog");
    fields.remove("verified_progress");
    if fields.get("operator_supplied_facts") == Some(&json!([])) {
        fields.remove("operator_supplied_facts");
    }
    fields.remove("delivery_watch");
    packet["capability_reference"]=json!("Use role_capabilities in the runtime envelope; current native completion gates are observations, not authority.");
}

#[cfg(test)]
mod tests {
    fn batch_handoffs() -> Vec<Value> {
        let arguments = json!({"op":"create","batch":"inventory","path":"inventory.csv","expected_sha256":"a".repeat(64)});
        let output = json!({"batch":"inventory","creator":"Importer","source_path":"inventory.csv","source_sha256":"a".repeat(64)});
        let receipt = json!({"actor":"Importer","phase":"worker","tool":"item_batch","policy_revision":7,"status":"completed",
            "arguments_sha256":gents_local_mcp::digest(arguments.to_string().as_bytes()),
            "result_sha256":gents_local_mcp::digest(output.to_string().as_bytes())});
        vec![
            json!({"stage":0,"actor":"Importer","accepted":true,"policy_revision":7,
            "assignment":{"actor":"Importer","task":"Import the inventory"},
            "native_results":[{"tool":"item_batch","value":output,"receipt":receipt}]}),
        ]
    }

    #[test]
    fn common_assignment_constructor_preserves_batch_identity_for_recovery_and_workers() {
        let completed = batch_handoffs();
        let original = completed.clone();
        let expected = crate::ceo_team::handoff_view(&completed);
        let mut recovery = json!({"task":"Record the current item outcome","assignment":{"actor":"Reviewer"},
            "recent_evidence":[{"action":"image_review","result":{"generated_unverified":true}}],
            "tool_catalog":{"item_batch":{}},"verified_progress":{"tool_results":6}});
        compact_assignment_context(&mut recovery, &completed);
        assert_eq!(recovery["accepted_prior_stages"], expected);
        assert_eq!(
            recovery["accepted_prior_stages"][0]["native_results"][0]["value"]["creator"],
            "Importer"
        );
        let mut worker =
            json!({"task":"Record the current item outcome","ceo_stage":{"actor":"Reviewer"}});
        compact_assignment_context(&mut worker, &completed);
        assert_eq!(worker["accepted_prior_stages"], expected);
        assert_eq!(completed, original);
        let once = recovery.clone();
        compact_assignment_context(&mut recovery, &completed);
        assert_eq!(recovery, once);
        compact_assignment_context(&mut recovery, &[]);
        assert_eq!(recovery["accepted_prior_stages"], json!([]));
    }

    #[test]
    fn existing_byte_and_optional_reduction_keep_constructor_handoffs_intact() {
        let completed = batch_handoffs();
        let mut task = json!({"task":"Record the item with honest uncertainty","criteria":["Use actual native evidence"],
            "assignment":{"actor":"Reviewer"},"evidence_policy_revision":7,
            "recent_evidence":[{"optional":"x".repeat(20_000)}]});
        compact_assignment_context(&mut task, &completed);
        let expected = crate::ceo_team::handoff_view(&completed);
        let packet = json!({"task_input":task,"role_skills":["optional advice".repeat(2_000)],
            "company_context":{"records":["optional memory".repeat(2_000)]}})
        .to_string();
        for reduced in [
            crate::context::compact(&packet, 4_000).unwrap(),
            crate::context::trim_optional(&packet, 4_000).unwrap(),
        ] {
            let decoded: Value = serde_json::from_str(&reduced).unwrap();
            assert_eq!(decoded["task_input"]["accepted_prior_stages"], expected);
            assert_eq!(decoded["task_input"]["task"], task["task"]);
            assert_eq!(decoded["task_input"]["criteria"], task["criteria"]);
            assert_eq!(decoded["task_input"]["evidence_policy_revision"], 7);
        }
    }

    fn document_record(value: &str) -> Value {
        let source = format!("A,B,C\r\n{value},{value},{value}\r\n");
        let hash = gents_local_mcp::digest(source.as_bytes());
        let args = json!({"op":"read","path":"inventory.csv","expected_sha256":hash});
        let output = json!({"columns":["A","B","C"],"rows":[{"A":value,"B":value,"C":value}],
            "source_path":"inventory.csv","source_sha256":hash,"sheet":null,"offset":0,
            "source_rows":[2],"next_offset":null,"total_rows":1,"untrusted_content":true,
            "model_calls":0,"provider_cost_usd":0});
        json!({"actor":"Collector","step":0,"action":"table_document","arguments":args,
            "result":{"ok":true,"result":output,"mcp_receipt":{"actor":"Collector","tool":"table_document",
            "phase":"worker","status":"completed","policy_revision":7,
            "arguments_sha256":gents_local_mcp::digest(args.to_string().as_bytes()),
            "result_sha256":gents_local_mcp::digest(output.to_string().as_bytes())}}})
    }

    #[test]
    fn original_document_identity_survives_optional_history_removal_without_source_values() {
        let record = document_record("ordinary item data");
        let history = vec![journal_view(&record, "tool-000000.json")];
        let mut packet = json!({"task":"Import the original inventory","criteria":["Preserve its bytes"],
            "evidence_policy_revision":7,"recent_evidence":history});
        attach_artifact_observations(
            &mut packet,
            &history,
            &[],
            "Collector",
            &observation_policy(),
        );
        let original =
            json!({"task_input":packet,"company_context":{"records":["optional".repeat(2000)]}})
                .to_string();
        let coverage = crate::context::artifact_input_coverage(&original)
            .unwrap()
            .unwrap();
        assert_eq!(coverage.count, 1);
        let compacted = crate::context::compact(&original, 2500).unwrap();
        let admitted = crate::context::trim_optional(&compacted, 1).unwrap();
        crate::context::check_artifact_input_coverage(&Some(coverage), &admitted).unwrap();
        let retained: Value = serde_json::from_str(&admitted).unwrap();
        assert_eq!(retained["task_input"]["recent_evidence"], json!([]));
        let view = &retained["task_input"]["artifact_observations"][0];
        assert_eq!(view["path"], record["arguments"]["path"]);
        assert_eq!(view["sha256"], record["result"]["result"]["source_sha256"]);
        assert_eq!(view["kind"], "document_source");
        assert_eq!(view["sheet"], Value::Null);
        assert_eq!(
            view["source_result_sha256"],
            record["result"]["mcp_receipt"]["result_sha256"]
        );
        assert_ne!(view["sha256"], view["source_result_sha256"]);
        assert!(view.get("rows").is_none() && view.get("mcp_receipt").is_none());
        assert!(!admitted.contains("ordinary item data"));
        assert_eq!(history[0]["result"], record["result"]);
    }

    #[test]
    fn bounded_document_journals_keep_original_receipts_but_optional_history_keeps_its_old_bound() {
        let value = "untrusted item cell ".repeat(120);
        assert!(value.len() < 4096);
        let record = document_record(&value);
        assert!(record.to_string().len() > 4000);
        assert!(record["result"]["result"].to_string().len() <= 16000);
        let history = vec![journal_view(&record, "tool-000000.json")];
        assert_eq!(history[0]["result"], record["result"]);
        let mut packet = json!({"recent_evidence":history});
        attach_artifact_observations(
            &mut packet,
            &history,
            &[],
            "Collector",
            &observation_policy(),
        );
        assert_eq!(packet["artifact_observations"].as_array().unwrap().len(), 1);
        assert!(packet["recent_evidence"][0]["result"]
            .get("mcp_receipt")
            .is_none());
        assert!(packet["recent_evidence"][0].to_string().len() < 4500);
        let once = packet.clone();
        compact_optional_native_history(&mut packet);
        assert_eq!(packet, once);
        assert_eq!(history[0]["result"], record["result"]);
        assert!(!packet["artifact_observations"].to_string().contains(&value));

        let mut oversized = record.clone();
        oversized["result"]["result"]["rows"][0]["A"] = json!("x".repeat(16000));
        oversized["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
            oversized["result"]["result"].to_string().as_bytes()
        ));
        assert!(!bounded_document_read(&oversized));
        assert!(journal_view(&oversized, "tool-000002.json")["result"]
            .get("mcp_receipt")
            .is_none());
        assert!(
            artifact_observations(&[oversized], &[], "Collector", &observation_policy()).is_empty()
        );
    }

    #[test]
    fn document_observations_require_matching_current_receipts_and_accepted_shared_sources() {
        let record = document_record("fixture data");
        let completed = vec![json!({"actor":"Collector","accepted":true,"policy_revision":7})];
        let policy = observation_policy();
        assert_eq!(
            artifact_observations(std::slice::from_ref(&record), &completed, "Reader", &policy)
                .len(),
            1
        );
        assert!(
            artifact_observations(std::slice::from_ref(&record), &[], "Reader", &policy).is_empty()
        );
        for (pointer, value) in [
            ("/result/mcp_receipt/policy_revision", json!(6)),
            ("/result/mcp_receipt/result_sha256", json!("forged")),
            ("/result/mcp_receipt/actor", json!("Reader")),
            ("/result/mcp_receipt/phase", json!("planner")),
            ("/result/ok", json!(false)),
        ] {
            let mut invalid = record.clone();
            *invalid.pointer_mut(pointer).unwrap() = value;
            assert!(
                artifact_observations(&[invalid], &completed, "Reader", &policy).is_empty(),
                "{pointer}"
            );
        }
        let mut revoked = policy.clone();
        revoked
            .grants
            .get_mut("Reader")
            .unwrap()
            .memory_from
            .clear();
        assert!(artifact_observations(
            std::slice::from_ref(&record),
            &completed,
            "Reader",
            &revoked
        )
        .is_empty());
        for (field, value) in [
            ("source_path", json!("another.csv")),
            ("source_sha256", json!("not a file hash")),
            ("sheet", json!(3)),
        ] {
            let mut invalid = record.clone();
            invalid["result"]["result"][field] = value;
            invalid["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
                invalid["result"]["result"].to_string().as_bytes()
            ));
            assert!(
                artifact_observations(&[invalid], &completed, "Reader", &policy).is_empty(),
                "{field}"
            );
        }
        let mut workbook = record.clone();
        workbook["arguments"]["path"] = json!("inventory.xlsx");
        workbook["result"]["result"]["source_path"] = json!("inventory.xlsx");
        workbook["result"]["result"]["sheet"] = json!("Owner Sheet");
        workbook["result"]["mcp_receipt"]["arguments_sha256"] = json!(gents_local_mcp::digest(
            workbook["arguments"].to_string().as_bytes()
        ));
        workbook["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
            workbook["result"]["result"].to_string().as_bytes()
        ));
        let views = artifact_observations(&[workbook], &completed, "Reader", &policy);
        assert_eq!(views[0]["sheet"], "Owner Sheet");
        assert_eq!(views[0]["kind"], "document_source");
        for (op, path) in [
            ("update_rows", "inventory.csv"),
            ("read", "../inventory.csv"),
        ] {
            let mut invalid = record.clone();
            invalid["arguments"]["op"] = json!(op);
            invalid["arguments"]["path"] = json!(path);
            invalid["result"]["result"]["source_path"] = json!(path);
            invalid["result"]["mcp_receipt"]["arguments_sha256"] = json!(gents_local_mcp::digest(
                invalid["arguments"].to_string().as_bytes()
            ));
            invalid["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
                invalid["result"]["result"].to_string().as_bytes()
            ));
            assert!(artifact_observations(&[invalid], &completed, "Reader", &policy).is_empty());
        }
    }

    #[test]
    fn history_is_only_a_lookup_hint_and_cannot_supply_current_claim_authority() {
        use gents_local_mcp::{authority::Authority, Phase, Scope};
        struct NeverOpen(std::cell::Cell<usize>);
        impl Authority for NeverOpen {
            fn open(&self, _: &Scope) -> anyhow::Result<rusqlite::Connection> {
                self.0.set(self.0.get() + 1);
                anyhow::bail!("fixture denies native lookup")
            }
        }
        let args = json!({"op":"claim","batch":"inventory"});
        let output = json!({"claimed":true,"token":"fixture"});
        let receipt = json!({"actor":"Worker","tool":"item_batch","phase":"worker","status":"completed","policy_revision":7,
            "arguments_sha256":gents_local_mcp::digest(args.to_string().as_bytes()),"result_sha256":gents_local_mcp::digest(output.to_string().as_bytes())});
        let record = json!({"actor":"Worker","action":"item_batch","arguments":args,"result":{"ok":true,"result":output,"mcp_receipt":receipt}});
        let access = json!({"tools":["item_batch:claim"],"skills":[],"memory_from":["Other"]});
        let policy:crate::governance::Policy=serde_json::from_value(json!({"revision":7,"master":"Worker","ceilings":{"Worker":access,"Other":access},"grants":{"Worker":access,"Other":access}})).unwrap();
        policy.validate().unwrap();
        let scope = Scope {
            company: "fixture".into(),
            owner: "owner".into(),
            run: uuid::Uuid::new_v4(),
            actor: "Worker".into(),
            phase: Phase::Worker,
            expected_revision: Some(7),
        };
        for (pointer, value) in [
            ("/actor", json!("Other")),
            ("/result/mcp_receipt/policy_revision", json!(6)),
            ("/result/mcp_receipt/result_sha256", json!("forged")),
            ("/result/mcp_receipt/phase", json!("planner")),
            ("/result/ok", json!(false)),
        ] {
            let mut invalid = record.clone();
            *invalid.pointer_mut(pointer).unwrap() = value;
            let authority = NeverOpen(std::cell::Cell::new(0));
            let mut packet = json!({"current_inventory_claim":{"untrusted":"discard"}});
            attach_current_claim(
                &mut packet,
                &[invalid],
                &policy,
                &gents_local_mcp::Registry::new(),
                &authority,
                &scope,
            )
            .unwrap();
            assert!(packet.get("current_inventory_claim").is_none());
            assert_eq!(authority.0.get(), 0);
        }
        let authority = NeverOpen(std::cell::Cell::new(0));
        let mut packet = json!({});
        let error = attach_current_claim(
            &mut packet,
            &[record],
            &policy,
            &gents_local_mcp::Registry::new(),
            &authority,
            &scope,
        )
        .unwrap_err();
        assert!(error.to_string().contains("unavailable"));
        assert_eq!(authority.0.get(), 1);
        assert!(packet.get("current_inventory_claim").is_none());
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn actual_native_current_row_survives_history_removal_and_closes_after_record() {
        use gents_local_mcp::{authority::SqliteAuthority, Phase, Registry, Scope};
        struct OwnedRoot(std::path::PathBuf);
        impl Drop for OwnedRoot {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let root = OwnedRoot(
            std::env::temp_dir().join(format!("gents-current-row-{}", uuid::Uuid::new_v4())),
        );
        std::fs::create_dir_all(&root.0).unwrap();
        let run = uuid::Uuid::new_v4();
        crate::company::operation(
            &root.0,
            "fixture",
            "owner",
            &json!({"op":"register","name":"Fixture"}),
        )
        .unwrap();
        let intake = json!({"idea":"Native row context fixture","acceptance":"Bounded source retention","exclusions":"No inference","timeline":"Fixture","company_signer":"Fixture","provider_signer":"Fixture","budget_usd":0,"max_model_calls":4});
        crate::company::operation(
            &root.0,
            "fixture",
            "owner",
            &json!({"op":"intake","run_id":run,"intake":intake}),
        )
        .unwrap();
        let db = crate::company::connect(&root.0, "fixture", "owner", false).unwrap();
        let digest: String = db
            .query_row(
                "SELECT digest FROM jobs WHERE run_id=?1",
                [run.to_string()],
                |r| r.get(0),
            )
            .unwrap();
        crate::company::operation(
            &root.0,
            "fixture",
            "owner",
            &json!({"op":"approve","run_id":run,"digest":digest}),
        )
        .unwrap();
        let access = json!({"tools":["item_batch:create","item_batch:claim","item_batch:record"],"skills":[],"memory_from":[]});
        let policy:crate::governance::Policy=serde_json::from_value(json!({"revision":1,"master":"Worker","ceilings":{"Worker":access},"grants":{"Worker":access}})).unwrap();
        crate::governance::save(&db, &run.to_string(), &policy, 0).unwrap();
        let scope = Scope {
            company: "fixture".into(),
            owner: "owner".into(),
            run,
            actor: "Worker".into(),
            phase: Phase::Worker,
            expected_revision: Some(1),
        };
        let workspace = root
            .0
            .join("data/companies/fixture/runs")
            .join(run.to_string())
            .join("workspace");
        std::fs::create_dir_all(&workspace).unwrap();
        let value = "actual large attribute ".repeat(110);
        let source = format!("A,B,C\n{value},{value},{value}\n");
        std::fs::write(workspace.join("inventory.csv"), &source).unwrap();
        let authority = SqliteAuthority::new(root.0.clone()).unwrap();
        let registry = Registry::new();
        registry.call(&authority,&scope,"item_batch",json!({"op":"create","batch":"inventory","path":"inventory.csv","expected_sha256":gents_local_mcp::digest(source.as_bytes())})).unwrap();
        let args = json!({"op":"claim","batch":"inventory"});
        let frame = registry
            .call(&authority, &scope, "item_batch", args.clone())
            .unwrap();
        let record = json!({"actor":"Worker","action":"item_batch","arguments":args,"result":{"ok":true,"result":frame["value"],"mcp_receipt":frame["receipt"]}});
        assert!(record.to_string().len() > 4000);
        let history = vec![journal_view(&record, "tool-000001.json")];
        let mut packet = json!({"task":"Process the current row","criteria":["Preserve source and uncertainty"],"recent_evidence":history});
        attach_current_claim(
            &mut packet,
            &history,
            &policy,
            &registry,
            &authority,
            &scope,
        )
        .unwrap();
        assert_eq!(
            packet["current_inventory_claim"]["token"],
            frame["value"]["token"]
        );
        assert_eq!(
            packet["current_inventory_claim"]["item"]["values"]["A"],
            value
        );
        assert!(packet["recent_evidence"][0]["result"]
            .get("mcp_receipt")
            .is_none());
        assert!(packet["recent_evidence"][0].to_string().len() < 5000);
        assert_eq!(history[0]["result"], record["result"]);
        let frozen = packet.clone();
        packet["verified_progress"] = json!({"scope":"Whole mission still has later work"});
        packet["delivery_watch"] = json!({"scope":"Legacy authoring activity"});
        packet["local_model_access"] = json!({"ceilings":{"max_model_calls":4}});
        compact_assignment_context(&mut packet, &[]);
        assert!(packet.get("verified_progress").is_none());
        assert!(packet.get("delivery_watch").is_none());
        assert_eq!(
            packet["current_inventory_claim"],
            frozen["current_inventory_claim"]
        );
        assert_eq!(packet["task"], frozen["task"]);
        assert_eq!(packet["criteria"], frozen["criteria"]);
        assert_eq!(
            packet["local_model_access"]["ceilings"]["max_model_calls"],
            4
        );
        let input =
            json!({"task_input":packet,"company_context":{"records":["optional".repeat(6000)]}})
                .to_string();
        let coverage = crate::context::inventory_claim_input_coverage(&input).unwrap();
        assert_eq!(coverage.as_ref().unwrap().count, 1);
        let compacted = crate::context::compact(&input, 24000).unwrap();
        let admitted = crate::context::trim_optional(&compacted, 1).unwrap();
        crate::context::check_inventory_claim_input_coverage(&coverage, &admitted).unwrap();
        let retained: Value = serde_json::from_str(&admitted).unwrap();
        assert_eq!(retained["task_input"]["recent_evidence"], json!([]));
        assert_eq!(
            retained["task_input"]["current_inventory_claim"],
            packet["current_inventory_claim"]
        );
        assert_eq!(retained["task_input"]["criteria"], packet["criteria"]);
        registry.call(&authority,&scope,"item_batch",json!({"op":"record","batch":"inventory","row_index":0,"token":frame["value"]["token"],"state":"unresolved","note":"Native current context fixture, no item finding","observed":{},"evidence":[]})).unwrap();
        attach_current_claim(
            &mut packet,
            &history,
            &policy,
            &registry,
            &authority,
            &scope,
        )
        .unwrap();
        assert!(packet.get("current_inventory_claim").is_none());
    }
    #[test]
    fn complete_native_claims_keep_values_token_and_original_receipt_above_excerpt_limit() {
        let args = json!({"op":"claim","batch":"inventory"});
        let output = json!({"claimed":true,"batch":"inventory","creator":"Researcher","token":"00000000-0000-4000-8000-000000000001",
            "item":{"row_index":0,"values":{"A":"native source value ".repeat(120),"B":"native source value ".repeat(120),"C":"native source value ".repeat(120)}}});
        let receipt = json!({"actor":"Researcher","tool":"item_batch","phase":"worker","status":"completed","policy_revision":7,
            "arguments_sha256":gents_local_mcp::digest(args.to_string().as_bytes()),"result_sha256":gents_local_mcp::digest(output.to_string().as_bytes())});
        let record = json!({"actor":"Researcher","action":"item_batch","arguments":args,"item_claim_identity":"a".repeat(64),
            "result":{"ok":true,"result":output,"mcp_receipt":receipt}});
        assert!(record.to_string().len() > 4000 && output.to_string().len() < 14000);
        let view = journal_view(&record, "tool-000001.json");
        assert_eq!(view["result"], record["result"]);
        assert_eq!(view["result"]["result"]["token"], output["token"]);
        assert_eq!(
            view["result"]["result"]["item"]["values"],
            output["item"]["values"]
        );
        assert_eq!(view["item_claim_identity"], record["item_claim_identity"]);
    }
    #[test]
    fn large_claim_journals_keep_loop_identity_without_turning_it_into_a_receipt() {
        let record = json!({"actor":"Researcher","action":"item_batch","arguments":{"op":"claim","batch":"inventory"},
            "item_claim_identity":"a".repeat(64),"result":{"ok":true,"result":{"large":"x".repeat(14000)}}});
        let view = journal_view(&record, "tool-000010.json");
        assert_eq!(view["item_claim_identity"], record["item_claim_identity"]);
        assert_eq!(view["full_result"], "tool-000010.json");
        assert!(view["result"].get("mcp_receipt").is_none());
        assert!(view.to_string().len() < 5000);
    }
    #[test]
    fn recovery_catalog_deduplicates_only_exact_metadata_and_preserves_required_work() {
        let mut packet = serde_json::json!({"task":"Preserve the original goal","criteria":["Every original criterion"],"request":{"action":"files","arguments":{"op":"read","path":"observed.txt"}},"recent_evidence":[{"verified":"actual observation"}],"tool_catalog":{"files":"compiled exact description","web_read":"different retained description","custom":{"input_schema":{"type":"object"}}}});
        let original = packet.clone();
        super::deduplicate_catalog(
            &mut packet,
            &[
                serde_json::json!({"id":"files","contract":"compiled exact description"}),
                serde_json::json!({"id":"web_read","contract":"compiled current description"}),
                serde_json::json!({"id":"custom","contract":"custom"}),
            ],
        );
        assert!(packet["tool_catalog"].get("files").is_none());
        for key in ["web_read", "custom"] {
            assert_eq!(packet["tool_catalog"][key], original["tool_catalog"][key]);
        }
        for key in ["task", "criteria", "request", "recent_evidence"] {
            assert_eq!(packet[key], original[key]);
        }
    }
    #[test]
    fn current_source_pages_survive_optional_history_compaction_and_exclude_stale_bytes() {
        let page = json!({"actor":"Author","action":"files","arguments":{"op":"read","path":"a.py"},"result":{"ok":true,"mcp_receipt":{"policy_revision":2},"result":{"text":"α".repeat(2500),"bytes":5000,"sha256":"current","offset_bytes":0,"next_offset_bytes":5000}}});
        let diagnostic = json!([{"current_source_available":true,"policy_revision":2,"current_source_custody":{"a.py":{"source_sha256":"current"}}}]);
        let mut old = page.clone();
        old["result"]["result"]["sha256"] = json!("old");
        let pages = super::source_pages(&[old, page.clone(), page.clone()], &diagnostic, "Author");
        assert_eq!(pages, vec![page.clone()]);
        assert!(super::source_pages(&[page], &diagnostic, "Other").is_empty());
        let packet = json!({"task_input":{"task":"Repair exactly this source","source_pages":pages,"recent_evidence":["optional".repeat(1000)]}});
        let trimmed: Value = serde_json::from_str(
            &crate::context::trim_optional(&packet.to_string(), 1000).unwrap(),
        )
        .unwrap();
        assert_eq!(
            trimmed["task_input"]["source_pages"],
            packet["task_input"]["source_pages"]
        );
    }
    #[test]
    fn stateful_rejections_keep_changed_identity_and_page_separate_without_cross_stage_feedback() {
        let a = serde_json::json!({"rejected_proposal":{"actor":"Author","ceo_stage":1,"action":"files","arguments":{"op":"read","path":"a.py","offset_bytes":0},"verification_identity":"old"}});
        let mut b = a.clone();
        b["rejected_proposal"]["verification_identity"] = serde_json::json!("new");
        let mut c = b.clone();
        c["rejected_proposal"]["arguments"]["offset_bytes"] = serde_json::json!(8192);
        let history = vec![
            a.clone(),
            a,
            b,
            c,
            serde_json::json!({"rejected_proposal":{"action":"shell","arguments":{"command":"python"}}}),
        ];
        let feedback = super::stateful_rejections(&history, Some(1));
        assert_eq!(feedback.len(), 3);
        assert_eq!(feedback[0]["arguments"]["offset_bytes"], 8192);
        assert!(super::stateful_rejections(&history, Some(2)).is_empty());
    }
    #[test]
    fn native_file_pages_keep_exact_source_offsets_and_receipts_without_string_clipping() {
        let text = format!("{}\nassert final_line", "α".repeat(3500));
        let record = serde_json::json!({"actor":"Author","ceo_stage":2,"action":"files","arguments":{"op":"read","path":"tests.py"},
            "result":{"ok":true,"result":{"text":text,"bytes":text.len(),"offset_bytes":8191,"next_offset_bytes":8191+text.len(),"truncated":true,"sha256":"a".repeat(64)},"mcp_receipt":{"status":"completed","result_sha256":"b".repeat(64)}}});
        let original = record.clone();
        let view = super::journal_view(&record, "tool-000003.json");
        assert_eq!(view["result"], record["result"]);
        assert_eq!(view["ceo_stage"], 2);
        assert!(view.get("result_excerpt").is_none());
        assert_eq!(view["full_result"], "tool-000003.json");
        assert_eq!(record, original);
        for (action, ok) in [("python_check", true), ("files", false)] {
            let mut other = record.clone();
            other["action"] = serde_json::json!(action);
            other["result"]["ok"] = serde_json::json!(ok);
            let bounded = super::journal_view(&other, "tool-000003.json");
            assert!(bounded["result_excerpt"].as_str().unwrap().chars().count() <= 3500);
            assert!(bounded["result"].get("result").is_none());
        }
    }
    fn artifact_record() -> Value {
        let args = json!({"op":"page","url":"https://fixture.invalid/","output":"source.png"});
        let output = json!({"artifact":{"path":"source.png","sha256":gents_local_mcp::digest(b"synthetic pixels"),"bytes":16},
            "text_preview":"untrusted source text ".repeat(45),
            "runtime_inputs":(0..24).map(|i|json!({"path":format!("scripts/adapter-{i}.mjs"),"sha256":"a".repeat(64)})).collect::<Vec<_>>()});
        json!({"actor":"Collector","ceo_stage":1,"step":4,"action":"public_capture","arguments":args,
            "result":{"ok":true,"result":output,"mcp_receipt":{"actor":"Collector","tool":"public_capture","phase":"worker","status":"completed","policy_revision":7,
                "arguments_sha256":gents_local_mcp::digest(args.to_string().as_bytes()),"result_sha256":gents_local_mcp::digest(output.to_string().as_bytes())}}})
    }
    fn observation_policy() -> crate::governance::Policy {
        serde_json::from_value(json!({"revision":7,"master":"Collector",
            "ceilings":{"Collector":{"tools":[],"skills":[],"memory_from":[]},"Reader":{"tools":[],"skills":[],"memory_from":["Collector"]}},
            "grants":{"Collector":{"tools":[],"skills":[],"memory_from":[]},"Reader":{"tools":[],"skills":[],"memory_from":["Collector"]}}})).unwrap()
    }
    #[test]
    fn artifact_observations_survive_both_compaction_passes_without_promoting_receipts() {
        let record = artifact_record();
        let completed = vec![json!({"actor":"Collector","accepted":true,"policy_revision":7})];
        let mut task = json!({"task":"Review actual retained pixels","criteria":["Generated observations are unverified"],"assignment":{"actor":"Reader"},"evidence_policy_revision":7,"recent_evidence":[record]});
        attach_artifact_observations(
            &mut task,
            std::slice::from_ref(&record),
            &completed,
            "Reader",
            &observation_policy(),
        );
        let packet = json!({"task_input":task,"envelope":{"recipient_gent":"Reader","policy_revision":7},"company_context":{"records":["optional".repeat(1000)]}});
        let original = packet.to_string();
        let coverage = crate::context::artifact_input_coverage(&original)
            .unwrap()
            .unwrap();
        assert_eq!(coverage.count, 1);
        let first = crate::context::compact(&original, 1800).unwrap();
        let admitted = crate::context::trim_optional(&first, 1).unwrap();
        let retained: Value = serde_json::from_str(&admitted).unwrap();
        assert_eq!(retained["task_input"]["recent_evidence"], json!([]));
        assert_eq!(
            retained["task_input"]["artifact_observations"],
            task["artifact_observations"]
        );
        assert_eq!(retained["task_input"]["task"], task["task"]);
        assert_eq!(retained["task_input"]["criteria"], task["criteria"]);
        crate::context::check_artifact_input_coverage(&Some(coverage.clone()), &admitted).unwrap();
        let observation = &retained["task_input"]["artifact_observations"][0];
        assert_eq!(
            observation["sha256"],
            record["result"]["result"]["artifact"]["sha256"]
        );
        assert_eq!(
            observation["source_result_sha256"],
            record["result"]["mcp_receipt"]["result_sha256"]
        );
        assert_ne!(observation["sha256"], observation["source_result_sha256"]);
        assert!(observation.get("mcp_receipt").is_none());
        assert!(!admitted.contains("untrusted source text"));
        let mut altered = retained.clone();
        altered["task_input"]["artifact_observations"][0]["sha256"] = json!("b".repeat(64));
        assert!(crate::context::check_artifact_input_coverage(
            &Some(coverage.clone()),
            &altered.to_string()
        )
        .is_err());
        altered["task_input"]
            .as_object_mut()
            .unwrap()
            .remove("artifact_observations");
        assert!(crate::context::check_artifact_input_coverage(
            &Some(coverage),
            &altered.to_string()
        )
        .is_err());
    }
    #[test]
    fn artifact_observations_require_current_epoch_shared_accepted_actor_and_consistent_receipt() {
        let record = artifact_record();
        let completed = vec![json!({"actor":"Collector","accepted":true,"policy_revision":7})];
        let policy = observation_policy();
        let observe = |record: Value, completed: &[Value], policy: &crate::governance::Policy| {
            artifact_observations(&[record], completed, "Reader", policy)
        };
        assert_eq!(observe(record.clone(), &completed, &policy).len(), 1);
        assert_eq!(
            artifact_observations(std::slice::from_ref(&record), &[], "Collector", &policy).len(),
            1
        );
        assert!(observe(record.clone(), &[], &policy).is_empty());
        for (pointer, value) in [
            ("/result/mcp_receipt/policy_revision", json!(6)),
            ("/result/mcp_receipt/result_sha256", json!("a".repeat(64))),
            (
                "/result/mcp_receipt/arguments_sha256",
                json!("a".repeat(64)),
            ),
            ("/result/mcp_receipt/actor", json!("Reader")),
            ("/result/mcp_receipt/phase", json!("judge")),
            ("/result/mcp_receipt/status", json!("rejected")),
            ("/result/ok", json!(false)),
        ] {
            let mut invalid = record.clone();
            *invalid.pointer_mut(pointer).unwrap() = value;
            assert!(
                observe(invalid, &completed, &policy).is_empty(),
                "{pointer}"
            );
        }
        for invalid in [
            json!({"actor":"Collector","accepted":false,"policy_revision":7}),
            json!({"actor":"Collector","accepted":true,"policy_revision":6}),
        ] {
            assert!(observe(record.clone(), &[invalid], &policy).is_empty());
        }
        let mut revoked = policy;
        revoked
            .grants
            .get_mut("Reader")
            .unwrap()
            .memory_from
            .clear();
        assert!(observe(record, &completed, &revoked).is_empty());
    }
    #[test]
    fn artifact_observations_keep_latest_file_identity_and_native_inspection_without_source_text() {
        let old = artifact_record();
        let mut latest = old.clone();
        latest["result"]["result"] = json!({"artifact":{"path":"source.png","sha256":"b".repeat(64)},"text_preview":"UNTRUSTED"});
        latest["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
            latest["result"]["result"].to_string().as_bytes()
        ));
        let mut inspected = latest.clone();
        inspected["action"] = json!("image_asset");
        inspected["arguments"] = json!({"op":"inspect","path":"item.png"});
        inspected["result"]["result"] = json!({"source_path":"item.png","source_sha256":"c".repeat(64),"width":252,"height":190});
        inspected["result"]["mcp_receipt"]["tool"] = json!("image_asset");
        inspected["result"]["mcp_receipt"]["arguments_sha256"] = json!(gents_local_mcp::digest(
            inspected["arguments"].to_string().as_bytes()
        ));
        inspected["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
            inspected["result"]["result"].to_string().as_bytes()
        ));
        let views = artifact_observations(
            &[old, latest, inspected],
            &[],
            "Collector",
            &observation_policy(),
        );
        assert_eq!(views.len(), 2);
        assert_eq!(views[0]["path"], "item.png");
        assert_eq!(views[0]["sha256"], "c".repeat(64));
        assert_eq!(views[1]["path"], "source.png");
        assert_eq!(views[1]["sha256"], "b".repeat(64));
        assert!(!json!(views).to_string().contains("UNTRUSTED"));
    }
    #[test]
    fn artifact_observations_bound_total_bytes_and_count_without_truncating_paths() {
        let records: Vec<_> = (0..20)
            .map(|index| {
                let mut record = artifact_record();
                record["result"]["result"]["artifact"]["path"] = json!(format!(
                    "{index}/{}/{}/{}/{}.png",
                    "a".repeat(110),
                    "b".repeat(110),
                    "c".repeat(110),
                    "d".repeat(110)
                ));
                record["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
                    record["result"]["result"].to_string().as_bytes()
                ));
                record
            })
            .collect();
        let views = artifact_observations(&records, &[], "Collector", &observation_policy());
        assert!(!views.is_empty() && views.len() < 8);
        assert!(json!(views).to_string().len() <= 4096);
        for view in views {
            assert!(view["path"].as_str().unwrap().ends_with(".png"));
        }
    }
    #[test]
    fn small_native_artifacts_keep_structured_pixels_metadata_and_original_receipts() {
        let record = artifact_record();
        let original = record.clone();
        assert!(record.to_string().len() > 4000 && record.to_string().len() < 8192);
        let view = journal_view(&record, "tool-000004.json");
        assert_eq!(view["result"], record["result"]);
        assert_eq!(view["arguments"], record["arguments"]);
        assert_eq!(view["full_result"], "tool-000004.json");
        assert!(view.get("result_excerpt").is_none());
        assert_eq!(record, original);
    }
    #[test]
    fn large_capture_handoffs_keep_a_locator_separate_from_the_original_receipt() {
        let mut record = artifact_record();
        let id = "539501c0-2ede-43df-af6d-bb8512110d21";
        record["result"]["result"]["capture_id"] = json!(id);
        record["result"]["result"]["source_tool"] = json!("public_capture");
        record["result"]["result"]["kind"] = json!("page_screenshot");
        record["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
            record["result"]["result"].to_string().as_bytes()
        ));
        let original = record.clone();
        let retained = journal_view(&record, "tool-000004.json");
        let handoff = handoff_result(&retained);
        assert_eq!(handoff["value"]["omitted"], true);
        assert_eq!(handoff["artifact_reference"]["capture_id"], id);
        assert_eq!(handoff["artifact_reference"]["source_actor"], "Collector");
        assert_eq!(
            handoff["artifact_reference"]["artifact"],
            record["result"]["result"]["artifact"]
        );
        assert_eq!(handoff["receipt"], record["result"]["mcp_receipt"]);
        assert_eq!(
            handoff["artifact_reference"]["source_result_sha256"],
            handoff["receipt"]["result_sha256"]
        );
        assert_ne!(
            handoff["receipt"]["result_sha256"],
            gents_local_mcp::digest(handoff["artifact_reference"].to_string().as_bytes())
        );
        assert!(handoff["artifact_reference"].to_string().len() <= 2048);
        assert!(!handoff.to_string().contains("untrusted source text"));
        assert_eq!(record, original);
        let completed = vec![
            json!({"native_results":[handoff],"actor":"Collector","accepted":true,"policy_revision":7}),
        ];
        assert_eq!(
            crate::ceo_team::handoff_view(&completed)[0]["native_results"][0]["artifact_reference"]
                ["capture_id"],
            id
        );
    }
    #[test]
    fn handoff_locators_reject_inconsistent_receipts_and_exclude_unbounded_or_unrelated_fields() {
        for (pointer, value) in [
            ("/result/ok", json!(false)),
            ("/result/mcp_receipt/tool", json!("other_tool")),
            ("/result/mcp_receipt/actor", json!("Other actor")),
            ("/result/mcp_receipt/phase", json!("planner")),
            ("/result/mcp_receipt/status", json!("rejected")),
            ("/result/mcp_receipt/policy_revision", json!(0)),
            ("/result/mcp_receipt/arguments_sha256", json!("forged")),
            ("/result/mcp_receipt/result_sha256", json!("forged")),
            ("/result/result/artifact/path", json!("../outside.png")),
            ("/result/result/artifact/sha256", json!("not a hash")),
            ("/result/result/artifact/path", json!("a".repeat(3000))),
        ] {
            let mut record = artifact_record();
            *record.pointer_mut(pointer).unwrap() = value;
            if pointer.starts_with("/result/result/") {
                record["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
                    record["result"]["result"].to_string().as_bytes()
                ));
            }
            let view = handoff_result(&record);
            assert!(view.get("artifact_reference").is_none(), "{pointer}");
            assert_eq!(view["receipt"], record["result"]["mcp_receipt"]);
        }
        let mut record = artifact_record();
        record["result"]["result"]["capture_id"] = json!("539501c0-2ede-43df-af6d-bb8512110d21");
        record["result"]["result"]["kind"] = json!("page_screenshot");
        record["result"]["result"]["source_tool"] = json!("other_tool");
        record["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
            record["result"]["result"].to_string().as_bytes()
        ));
        let view = handoff_result(&record);
        assert!(view["artifact_reference"]["artifact"].is_object());
        assert!(view["artifact_reference"].get("capture_id").is_none());
        record["result"]["result"] = json!({"small":"unchanged"});
        let small = handoff_result(&record);
        assert_eq!(small["value"], record["result"]["result"]);
        assert!(small.get("artifact_reference").is_none());
    }
    #[test]
    fn artifact_context_requires_matching_receipt_fields_and_a_bounded_result() {
        for (pointer, value) in [
            ("/result/ok", json!(false)),
            ("/result/mcp_receipt/tool", json!("other_tool")),
            ("/result/mcp_receipt/actor", json!("Other actor")),
            ("/result/mcp_receipt/status", json!("rejected")),
            ("/result/mcp_receipt/phase", json!("planner")),
            ("/result/mcp_receipt/policy_revision", json!(0)),
            ("/result/mcp_receipt/arguments_sha256", json!("forged")),
            ("/result/mcp_receipt/result_sha256", json!("forged")),
            ("/result/result/artifact/sha256", json!("not a hash")),
            ("/result/result/artifact/path", json!("../outside.png")),
        ] {
            let mut record = artifact_record();
            *record.pointer_mut(pointer).unwrap() = value;
            if pointer.starts_with("/result/result/") {
                record["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
                    record["result"]["result"].to_string().as_bytes()
                ));
            }
            let view = journal_view(&record, "tool-000004.json");
            assert!(view.get("result_excerpt").is_some(), "{pointer}");
            assert!(view["result"].get("mcp_receipt").is_none());
        }
        let mut huge = artifact_record();
        huge["result"]["result"]["text_preview"] = json!("x".repeat(9000));
        huge["result"]["mcp_receipt"]["result_sha256"] = json!(gents_local_mcp::digest(
            huge["result"]["result"].to_string().as_bytes()
        ));
        assert!(journal_view(&huge, "tool-000004.json")
            .get("result_excerpt")
            .is_some());
    }
    use super::*;
    #[test]
    fn exact_goal_duplicates_are_aliased_without_truncating_or_changing_requirements() {
        let task = "complete requirement ".repeat(1000);
        let mut packet = json!({"task":task,"original_goal":task,"criteria":["all checks"],"original_definition_of_done":["all checks"]});
        deduplicate_goals(&mut packet);
        assert_eq!(packet["task"], task);
        assert_eq!(packet["criteria"], json!(["all checks"]));
        assert_eq!(packet["goal_aliases"]["original_goal"], "/task");
        assert!(packet.get("original_goal").is_none());
        let mut stage = json!({"task":"stage","original_goal":"whole goal","criteria":["stage"],"original_definition_of_done":["whole"]});
        let before = stage.clone();
        deduplicate_goals(&mut stage);
        assert_eq!(stage, before);
    }
    #[test]
    fn blocked_source_bodies_are_hashed_only_in_the_prompt_view() {
        let source = "old source body ".repeat(100);
        let proposal = json!({"action":"files","arguments":{"op":"write","path":"candidate.rs","content":source}});
        let view = blocked_request(&proposal);
        assert!(view["arguments"].get("content").is_none());
        assert_eq!(
            view["arguments"]["content_sha256"],
            gents_local_mcp::digest(source.as_bytes())
        );
        assert_eq!(view["arguments"]["path"], "candidate.rs");
        assert_eq!(proposal["arguments"]["content"], source);
        assert!(!view.to_string().contains("old source body"));
        assert_eq!(
            blocked_request(&json!({"action":"resources","arguments":{}}))["arguments"],
            json!({})
        );
    }
    #[test]
    fn scoped_recovery_keeps_requirements_and_canonical_failures_without_duplicate_indexes() {
        let mut packet = json!({"task":"frozen task","native_checks":{"passed":false,"diagnostics":"compiler failure"},"recent_evidence":["actual result"],"tool_catalog":{"files":"duplicate"},"verified_progress":{"old":"index"},"operator_supplied_facts":[],"delivery_watch":{},"operator_answers":["frozen answer"]});
        packet["proposal_feedback"] = json!([{"executed":false,"proposed_source_policy":{"passed":false,"diagnostic":"syntax rejection"}}]);
        let feedback = packet["proposal_feedback"].clone();
        compact_assignment_context(&mut packet, &[]);
        assert_eq!(packet["proposal_feedback"], feedback);
        assert_eq!(packet["task"], "frozen task");
        assert_eq!(packet["native_checks"]["passed"], false);
        assert_eq!(packet["recent_evidence"], json!(["actual result"]));
        assert_eq!(packet["operator_answers"], json!(["frozen answer"]));
        assert!(packet.get("tool_catalog").is_none());
        assert!(packet.get("verified_progress").is_none());
    }
}
