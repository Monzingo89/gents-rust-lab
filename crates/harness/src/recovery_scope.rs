//! Changing the advisory model must not change the assigned agent or its grants.
use anyhow::{Context, Result};
use serde_json::{json, Map, Value};

pub struct View {
    pub actor: String,
    pub catalog: Value,
    pub assignment: Value,
    pub policy_revision: u64,
}

pub fn for_assignment(
    intake: &Value,
    stage: usize,
    policy: &crate::governance::Policy,
) -> Result<Option<View>> {
    if intake["ceo_plan"].is_null() {
        return Ok(None);
    }
    let stages = crate::ceo_team::parse(&intake["ceo_plan"])?;
    let assigned = stages
        .get(stage)
        .context("recovery stage exceeds frozen CEO team")?;
    let mut capabilities = crate::skills::capabilities_for_phase("worker")?;
    policy.filter(&assigned.actor, false, &mut capabilities);
    crate::skills::scope_capability_inputs(&mut capabilities);
    capabilities.retain(|capability| {
        capability["id"].as_str().is_some_and(|id| {
            id == "finish"
                || assigned
                    .tools
                    .iter()
                    .any(|tool| tool.split(':').next() == Some(id))
        })
    });
    let mut catalog: Map<String, Value> = capabilities
        .into_iter()
        .filter_map(|capability| {
            let id = capability["id"].as_str()?.to_string();
            Some((id, capability))
        })
        .collect();
    if policy.grants.get(&assigned.actor).is_some_and(|grant| {
        grant.tools.contains("item_batch") || grant.tools.contains("item_batch:claim")
    }) {
        if let Some(tool) = catalog.get_mut("item_batch") {
            tool["source_bound_dispatch_guard"] = json!(true);
        }
    }
    let mut paths: Vec<Value> = intake["required_rust_checks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|check| check["actor"] == assigned.actor)
        .map(|check| check["source_path"].clone())
        .collect();
    for name in ["angular_check_contracts", "dotnet_check_contracts"] {
        for contract in intake[name]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["actor"] == assigned.actor)
        {
            if contract["project_path"].is_string() {
                paths.push(contract["project_path"].clone());
            }
            paths.extend(
                contract["source_paths"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|p| p.is_string())
                    .cloned(),
            );
        }
    }
    if !paths.is_empty() {
        if intake["required_rust_checks"]
            .as_array()
            .is_some_and(|checks| checks.iter().any(|c| c["actor"] == assigned.actor))
        {
            if let Some(tool) = catalog.get_mut("rust_verify") {
                tool["source_bound_dispatch_guard"] = json!(true);
            }
        }
        if let Some(tool) = catalog.get_mut("files") {
            tool["source_bound_read_paths"] = json!(paths);
        }
    }
    if intake["python_check_contracts"]
        .as_array()
        .is_some_and(|contracts| {
            contracts
                .iter()
                .any(|contract| contract["actor"] == assigned.actor)
        })
    {
        if let Some(tool) = catalog.get_mut("python_check") {
            tool["source_bound_dispatch_guard"] = json!(true);
        }
    }
    if intake["dotnet_check_contracts"]
        .as_array()
        .is_some_and(|contracts| {
            contracts
                .iter()
                .any(|contract| contract["actor"] == assigned.actor)
        })
    {
        if let Some(tool) = catalog.get_mut("dotnet_check") {
            tool["source_bound_dispatch_guard"] = json!(true);
        }
        if intake["dotnet_check_contracts"]
            .as_array()
            .is_some_and(|contracts| {
                contracts.iter().any(|contract| {
                    contract["actor"] == assigned.actor && contract["api"].is_object()
                })
            })
        {
            if let Some(tool) = catalog.get_mut("dotnet_api_check") {
                tool["source_bound_dispatch_guard"] = json!(true);
            }
        }
    }
    if intake["angular_check_contracts"]
        .as_array()
        .is_some_and(|contracts| contracts.iter().any(|c| c["actor"] == assigned.actor))
    {
        if let Some(tool) = catalog.get_mut("angular_check") {
            tool["source_bound_dispatch_guard"] = json!(true);
        }
    }
    Ok(Some(View {
        actor: assigned.actor.clone(),
        catalog: Value::Object(catalog),
        assignment: json!(assigned),
        policy_revision: policy.revision,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_claim_deferral_tracks_the_current_claim_grant_only() {
        let intake = json!({"ceo_plan":{"assignments":[{"actor":"Researcher","task":"Process inventory rows","tools":["item_batch:claim"],"acceptance":[]}]}});
        let access = json!({"tools":["item_batch:create","item_batch:claim","finish"],"skills":[],"memory_from":[]});
        let mut policy:crate::governance::Policy=serde_json::from_value(json!({"revision":1,"master":"Researcher","ceilings":{"Researcher":access},"grants":{"Researcher":access}})).unwrap();
        assert_eq!(
            for_assignment(&intake, 0, &policy)
                .unwrap()
                .unwrap()
                .catalog["item_batch"]["source_bound_dispatch_guard"],
            true
        );
        policy
            .grants
            .get_mut("Researcher")
            .unwrap()
            .tools
            .remove("item_batch:claim");
        policy.revision += 1;
        assert!(for_assignment(&intake, 0, &policy)
            .unwrap()
            .unwrap()
            .catalog["item_batch"]
            .get("source_bound_dispatch_guard")
            .is_none());
    }
    #[test]
    fn assignment_prompt_inputs_match_operation_grants_without_changing_canonical_contracts() {
        let stages = vec![crate::ceo_team::Stage {
            actor: "Intake".into(),
            task: "Read the frozen inventory and initialize its durable batch".into(),
            tools: vec!["table_document:read".into(), "item_batch:create".into()],
            acceptance: vec![],
        }];
        let intake = json!({"ceo_plan":{"assignments":stages},"ceo_host_controls":crate::ceo_team::controls(&stages)});
        let access = json!({"tools":["table_document:read","item_batch:create","finish"],"skills":[],"memory_from":[]});
        let policy: crate::governance::Policy = serde_json::from_value(json!({"revision":1,"master":"Intake","ceilings":{"Intake":access},"grants":{"Intake":access}})).unwrap();
        policy.validate().unwrap();
        let canonical = crate::skills::describe_capability("worker", "item_batch").unwrap();
        let view = for_assignment(&intake, 0, &policy).unwrap().unwrap();
        for (tool, operation) in [("table_document", "read"), ("item_batch", "create")] {
            assert_eq!(
                gents_local_mcp::contracts::operation_names(&view.catalog[tool]["input_schema"]),
                [operation.to_owned()].into()
            );
        }
        assert_eq!(
            view.catalog["item_batch"]["contract_sha256"],
            canonical["contract_sha256"]
        );
        assert_eq!(
            crate::skills::describe_capability("worker", "item_batch").unwrap(),
            canonical
        );
        assert!(view.catalog.get("finish").is_some());
        assert!(policy
            .authorize(
                "Intake",
                "item_batch",
                &json!({"op":"claim","batch":"inventory"})
            )
            .is_err());
    }
    #[test]
    fn broker_discovery_and_questions_stay_with_the_frozen_actor_and_current_grants() {
        let stages = vec![crate::ceo_team::Stage {
            actor: "Researcher".into(),
            task: "Find permitted public sources; ask for missing non-secret requirements".into(),
            tools: vec!["web_search".into(), "web_read".into(), "ask_user".into()],
            acceptance: vec![],
        }];
        let intake = json!({"ceo_plan":{"assignments":stages,"planning_constraints":{"tool_ceiling":["web_search","web_read","ask_user"]}},"ceo_host_controls":crate::ceo_team::controls(&stages)});
        let access = json!({"tools":["web_search","web_read","ask_user","finish"],"skills":[],"memory_from":[]});
        let mut policy: crate::governance::Policy = serde_json::from_value(json!({"revision":1,"master":"Researcher","ceilings":{"Researcher":access},"grants":{"Researcher":access}})).unwrap();
        policy.validate().unwrap();
        crate::ceo_team::validate_policy(&intake, &policy).unwrap();
        let view = for_assignment(&intake, 0, &policy).unwrap().unwrap();
        assert_eq!(view.actor, "Researcher");
        assert_eq!(view.catalog.as_object().unwrap().len(), 4);
        for name in ["web_search", "web_read", "ask_user", "finish"] {
            assert!(view.catalog[name]["input_schema"].is_object());
            policy.authorize("Researcher", name, &json!({})).unwrap();
            assert!(policy.authorize("Other", name, &json!({})).is_err());
        }
        policy
            .grants
            .get_mut("Researcher")
            .unwrap()
            .tools
            .remove("web_read");
        policy.revision += 1;
        assert!(policy
            .authorize(
                "Researcher",
                "web_read",
                &json!({"url":"https://example.com"})
            )
            .is_err());
        let revoked = for_assignment(&intake, 0, &policy).unwrap().unwrap();
        assert_eq!(revoked.policy_revision, 2);
        assert!(revoked.catalog.get("web_read").is_none());
        assert!(revoked.catalog.get("ask_user").is_some());
        for denied in ["source_read", "browser", "email_send", "shell"] {
            assert!(revoked.catalog.get(denied).is_none());
        }
        policy
            .ceilings
            .get_mut("Researcher")
            .unwrap()
            .tools
            .insert("source_read".into());
        assert!(crate::ceo_team::validate_policy(&intake, &policy).is_err());
    }
    #[test]
    fn angular_recovery_requires_frozen_actor_contract_and_current_grants() {
        let mut intake = json!({"ceo_plan":{"assignments":[{"actor":"Author","task":"Validate Angular source","tools":["angular_check","files:read"],"acceptance":[]}]},"angular_check_contracts":[{"actor":"Author","project_path":"ui/angular.json","source_paths":["ui/src/main.ts"]}]});
        let access =
            json!({"tools":["angular_check","files:read","finish"],"skills":[],"memory_from":[]});
        let mut policy:crate::governance::Policy=serde_json::from_value(json!({"revision":1,"master":"Author","ceilings":{"Author":access},"grants":{"Author":access}})).unwrap();
        let view = for_assignment(&intake, 0, &policy).unwrap().unwrap();
        assert_eq!(
            view.catalog["angular_check"]["source_bound_dispatch_guard"],
            true
        );
        assert_eq!(
            view.catalog["files"]["source_bound_read_paths"],
            json!(["ui/angular.json", "ui/src/main.ts"])
        );
        assert!(view.catalog.get("rust_verify").is_none());
        intake["angular_check_contracts"][0]["actor"] = json!("Other");
        assert!(for_assignment(&intake, 0, &policy)
            .unwrap()
            .unwrap()
            .catalog["angular_check"]["source_bound_dispatch_guard"]
            .is_null());
        intake["angular_check_contracts"][0]["actor"] = json!("Author");
        policy
            .grants
            .get_mut("Author")
            .unwrap()
            .tools
            .remove("angular_check");
        assert!(for_assignment(&intake, 0, &policy)
            .unwrap()
            .unwrap()
            .catalog
            .get("angular_check")
            .is_none());
    }
    #[test]
    fn dotnet_guard_requires_frozen_actor_contract_and_current_grant() {
        let mut intake = json!({"ceo_plan":{"assignments":[{"actor":"Author","task":"Build copied source","tools":["dotnet_check"],"acceptance":[]}]},"dotnet_check_contracts":[{"actor":"Author"}]});
        let access = json!({"tools":["dotnet_check","finish"],"skills":[],"memory_from":[]});
        let mut policy:crate::governance::Policy=serde_json::from_value(json!({"revision":1,"master":"Author","ceilings":{"Author":access},"grants":{"Author":access}})).unwrap();
        assert_eq!(
            for_assignment(&intake, 0, &policy)
                .unwrap()
                .unwrap()
                .catalog["dotnet_check"]["source_bound_dispatch_guard"],
            true
        );
        intake["dotnet_check_contracts"][0]["actor"] = json!("Other");
        assert!(for_assignment(&intake, 0, &policy)
            .unwrap()
            .unwrap()
            .catalog["dotnet_check"]["source_bound_dispatch_guard"]
            .is_null());
        intake["dotnet_check_contracts"][0]["actor"] = json!("Author");
        policy
            .grants
            .get_mut("Author")
            .unwrap()
            .tools
            .remove("dotnet_check");
        assert!(for_assignment(&intake, 0, &policy)
            .unwrap()
            .unwrap()
            .catalog
            .get("dotnet_check")
            .is_none());
    }
    #[test]
    fn recovery_keeps_actor_and_current_granular_grants_instead_of_executive_identity() {
        let intake = json!({"ceo_plan":{"assignments":[{"actor":"Author","task":"Implement and verify","tools":["files:read","files:write","rust_verify"],"acceptance":[]}]}});
        let access =
            json!({"tools":["files:read","rust_verify","finish"],"skills":[],"memory_from":[]});
        let policy:crate::governance::Policy=serde_json::from_value(json!({"revision":2,"master":"Author","ceilings":{"Author":access},"grants":{"Author":access}})).unwrap();
        let view = for_assignment(&intake, 0, &policy).unwrap().unwrap();
        assert_eq!(view.actor, "Author");
        assert_eq!(view.policy_revision, 2);
        assert!(view.catalog.get("rust_verify").is_some());
        assert_eq!(
            view.catalog["files"]["granted_operations"],
            json!(["files:read"])
        );
        for denied in [
            "resources",
            "shell",
            "access_delegate",
            "memory_search",
            "model_select",
        ] {
            assert!(view.catalog.get(denied).is_none());
        }
        assert!(for_assignment(&intake, 1, &policy).is_err());
        assert!(for_assignment(&json!({}), 0, &policy).unwrap().is_none());
    }
}
