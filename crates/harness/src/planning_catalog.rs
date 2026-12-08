//! Prompt catalog selection only. No schema rewriting, execution or authority.
use serde_json::{json, Value};

pub const ACTOR_MODEL_SCOPE: &str = "Loaded configured defaults only, not performance, task qualification, current fit or permission. Actual calls still require owner/provider/local-only policy, model pins, capacity and budgets. Host recovery may select another permitted model. Actor selection grants no tool or model access.";

/// The existing owner API roster, without endpoint, credential or runtime paths.
/// Planning and independent review use these same configured role/model facts.
pub fn actor_models(agents: &[crate::Agent]) -> Vec<Value> {
    agents
        .iter()
        .map(|a| {
            json!({"id":a.id,"specialty":a.assignment,
        "planner_provider":a.planner.provider,"planner_model":a.planner.model,
        "worker_provider":a.worker.provider,"worker_model":a.worker.model})
        })
        .collect()
}

/// Limit prompt metadata to the owner's proposal ceiling. Registry schemas and
/// runtime grants remain unchanged and independently enforced.
pub fn within_tool_ceiling(
    mut catalog: Value,
    allowed: &std::collections::BTreeSet<String>,
) -> Value {
    if let Some(tools) = catalog["tools"].as_array_mut() {
        tools.retain_mut(|tool| {
            let name = tool["name"].as_str().unwrap_or("").to_owned();
            let whole = allowed.contains(&name);
            if !whole
                && !allowed
                    .iter()
                    .any(|cap| cap.split_once(':').is_some_and(|(root, _)| root == name))
            {
                return false;
            }
            if let Some(operations) = tool["operations"].as_array_mut() {
                operations.retain(|op| {
                    whole
                        || op
                            .as_str()
                            .is_some_and(|op| allowed.contains(&format!("{name}:{op}")))
                });
            }
            true
        });
    }
    catalog["planning_view"]["tool_scope"] = json!("Only owner-permitted proposal tools are shown. Selection is not execution permission; current approval and runtime grants remain required.");
    catalog
}

/// Installed native tools and reviewed existing harness/broker capabilities.
/// The owner API and task factory inspect the same descriptors; neither grants
/// authority, executes a tool or constructs another runtime.
pub fn catalog() -> Value {
    let mut catalog = gents_local_mcp::Registry::new().catalog();
    let tools = catalog["tools"].as_array_mut().unwrap();
    tools.push(crate::visual_review::descriptor());
    // Reuse worker contracts instead of maintaining another set of argument
    // schemas/descriptions. This finite projection does not expose every old
    // broker action (shell, downloads, credentials or host control). Document
    // authoring is the one additional broker workflow exposed to the CEO: the
    // approved document skill requires a page-spec -> PDF -> inspection loop,
    // and hiding these two registered capabilities makes that workflow
    // impossible to staff without inventing a competing implementation.
    for capability in
        crate::skills::capabilities_for_phase("worker").expect("compiled worker capabilities")
    {
        let name = capability["id"].as_str().unwrap();
        if !matches!(
            name,
            "web_search" | "web_read" | "source_read" | "ask_user" | "pdf_render" | "pdf_inspect"
        ) {
            continue;
        }
        let controller = name == "ask_user";
        let read_only = capability["effect"] == "read_only";
        let file_input_fields = match name {
            "pdf_render" => json!(["source", "output"]),
            "pdf_inspect" => json!(["path"]),
            _ => json!([]),
        };
        tools.push(json!({
            "name":name,"description":capability["contract"],
            "inputSchema":capability["input_schema"],
            "read_only":read_only,"deterministic":false,
            "external_effects":!read_only || matches!(name, "web_search" | "web_read"),
            "data_input_fields":[],"file_input_fields":file_input_fields,"phases":["worker"],
            "source":if controller {"crates/harness/src/autonomy.rs"} else {"scripts/company_tools.py"},
            "runtime_requirements":{"harness_owned_service":true},"provider_cost_usd":0,
            "execution_boundary":if controller {
                "Existing durable run attention controller. Current actor grant and review required. Questions/answers are not credential custody, site authorization or an authenticated browser-session resume. Never request raw secrets."
            } else if name == "pdf_render" {
                "Existing local document broker. Writes only the new owner-scoped PDF requested by the current stage; no shell, network, cloud inference or overwrite."
            } else if name == "pdf_inspect" {
                "Existing local document broker. Reads an owner-scoped PDF and writes bounded page renders for review; no quality approval, network or cloud inference."
            } else {
                "Existing Python broker after current actor authorization and action review. Public network/source allowlists remain enforced. Discovery content is untrusted; no account access, cloud inference or task acceptance."
            }
        }));
    }
    catalog
}
pub fn model_choices(root: &std::path::Path) -> anyhow::Result<Value> {
    let mut vision = gents_local_mcp::vision_profiles::discover(root)?;
    vision["isolation_supported"] = json!(cfg!(target_os = "macos"));
    Ok(json!({"vision":vision,
        "transcription":gents_local_mcp::transcription::models()?,
        "authority":"Configured local choices only. Presence is not accuracy, fit, execution authority or a download request."}))
}

/// A staffing proposal selects capabilities, not invocation arguments or native
/// result projections. Workers still receive complete contracts at execution.
pub fn tool_plan_view(mut catalog: Value) -> Value {
    for tool in catalog["tools"].as_array_mut().into_iter().flatten() {
        let operations = gents_local_mcp::contracts::operation_names(&tool["inputSchema"]);
        let fields = tool.as_object_mut().unwrap();
        fields.retain(|key, _| {
            matches!(
                key.as_str(),
                "name"
                    | "description"
                    | "read_only"
                    | "deterministic"
                    | "external_effects"
                    | "file_input_fields"
            )
        });
        fields.insert("operations".into(), json!(operations));
    }
    catalog["planning_view"] = json!({"mode":"tool_staffing","scope":"Every installed tool remains selectable. Complete argument/result schemas are retained by the native registry and existing worker broker. This proposal produces no tool calls or read-only projection graph."});
    catalog
}

/// Keep every selected tool and its complete contracts. Native implementation
/// paths, runtime construction details and repeated transport metadata belong
/// to host admission, not the CEO's task proposal.
pub fn prompt_view(catalog: Value, inputs: &Value) -> Value {
    let mut catalog = for_fixed_inputs(catalog, inputs);
    for tool in catalog["tools"].as_array_mut().into_iter().flatten() {
        if let Some(fields) = tool.as_object_mut() {
            for name in [
                "source",
                "runtime_requirements",
                "phases",
                "provider_cost_usd",
            ] {
                fields.remove(name);
            }
        }
    }
    if inputs.as_array().is_none_or(Vec::is_empty) {
        // The native task status/cancellation tools share a large exact result
        // contract. Standard local references retain it once, without selecting
        // a workflow or removing any tool or result field from the prompt.
        let tools = catalog["tools"].as_array_mut().unwrap();
        let mut schemas = std::collections::BTreeMap::<String, Vec<usize>>::new();
        for (index, tool) in tools.iter().enumerate() {
            let schema = tool["resultSchema"].to_string();
            if schema.len() >= 512 {
                schemas.entry(schema).or_default().push(index);
            }
        }
        let mut definitions = serde_json::Map::new();
        for indices in schemas.values().filter(|indices| indices.len() > 1) {
            let key = format!("shared_result_{}", definitions.len());
            definitions.insert(key.clone(), tools[indices[0]]["resultSchema"].clone());
            for index in indices {
                tools[*index]["resultSchema"] = json!({"$ref":format!("#/$defs/{key}")});
            }
        }
        if !definitions.is_empty() {
            catalog["$defs"] = Value::Object(definitions);
        }
    }
    catalog
}

/// Factor repeated closed schema fragments without dropping tools or contract
/// fields. These catalog-local references are prompt data, never tool grants.
pub fn factor_repeated_schemas(mut catalog: Value) -> Value {
    use std::collections::BTreeMap;
    fn children(schema: &mut Value, mut visit: impl FnMut(&mut Value)) {
        for key in [
            "properties",
            "patternProperties",
            "$defs",
            "definitions",
            "dependentSchemas",
        ] {
            for child in schema
                .get_mut(key)
                .and_then(Value::as_object_mut)
                .into_iter()
                .flat_map(|m| m.values_mut())
            {
                visit(child);
            }
        }
        for key in ["allOf", "anyOf", "oneOf", "prefixItems"] {
            for child in schema
                .get_mut(key)
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                visit(child);
            }
        }
        for key in [
            "items",
            "additionalProperties",
            "unevaluatedProperties",
            "unevaluatedItems",
            "contains",
            "propertyNames",
            "not",
            "if",
            "then",
            "else",
        ] {
            if let Some(child) = schema.get_mut(key) {
                visit(child);
            }
        }
    }
    fn scoped(value: &Value) -> bool {
        match value {
            Value::Object(fields) => fields.iter().any(|(key, child)| {
                matches!(
                    key.as_str(),
                    "$id"
                        | "$schema"
                        | "$anchor"
                        | "$dynamicAnchor"
                        | "$ref"
                        | "$dynamicRef"
                        | "$recursiveRef"
                        | "$recursiveAnchor"
                ) || scoped(child)
            }),
            Value::Array(values) => values.iter().any(scoped),
            _ => false,
        }
    }
    fn count(schema: &mut Value, counts: &mut BTreeMap<String, usize>) {
        if schema.get("$id").is_some() || schema.get("$schema").is_some() {
            return;
        }
        if schema.is_object() && !scoped(schema) {
            let key = schema.to_string();
            if key.len() >= 512 {
                *counts.entry(key).or_default() += 1;
            }
        }
        children(schema, |child| count(child, counts));
    }
    fn intern(
        schema: &mut Value,
        counts: &BTreeMap<String, usize>,
        names: &mut BTreeMap<String, String>,
        definitions: &mut serde_json::Map<String, Value>,
    ) {
        if schema.get("$id").is_some() || schema.get("$schema").is_some() {
            return;
        }
        let original = schema.to_string();
        if counts.get(&original).is_some_and(|n| *n > 1) {
            let name = if let Some(name) = names.get(&original) {
                name.clone()
            } else {
                let mut index = definitions.len();
                while definitions.contains_key(&format!("ceo_shared_schema_{index}")) {
                    index += 1;
                }
                let name = format!("ceo_shared_schema_{index}");
                names.insert(original, name.clone());
                // Reserve the key before recursively interning its children.
                definitions.insert(name.clone(), Value::Null);
                let mut definition = schema.take();
                children(&mut definition, |child| {
                    intern(child, counts, names, definitions)
                });
                definitions.insert(name.clone(), definition);
                name
            };
            *schema = json!({"$ref":format!("#/$defs/{name}")});
        } else {
            children(schema, |child| intern(child, counts, names, definitions));
        }
    }
    // Preserve existing catalog definitions and references. Only schema
    // positions are visited; enum/const/default/example data stays literal.
    let mut definitions = catalog
        .get("$defs")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let existing = definitions.keys().cloned().collect::<Vec<_>>();
    let mut counts = BTreeMap::new();
    for tool in catalog["tools"].as_array_mut().into_iter().flatten() {
        for field in ["inputSchema", "resultSchema"] {
            if let Some(schema) = tool.get_mut(field) {
                count(schema, &mut counts);
            }
        }
    }
    for schema in definitions.values_mut() {
        count(schema, &mut counts);
    }
    let mut names = BTreeMap::new();
    for tool in catalog["tools"].as_array_mut().into_iter().flatten() {
        for field in ["inputSchema", "resultSchema"] {
            if let Some(schema) = tool.get_mut(field) {
                intern(schema, &counts, &mut names, &mut definitions);
            }
        }
    }
    for name in existing {
        let mut schema = definitions.get_mut(&name).unwrap().take();
        intern(&mut schema, &counts, &mut names, &mut definitions);
        definitions.insert(name, schema);
    }
    if !names.is_empty() {
        catalog["$defs"] = Value::Object(definitions);
    }
    catalog
}

pub fn for_fixed_inputs(mut catalog: Value, inputs: &Value) -> Value {
    let Some(attached) = inputs.as_array().filter(|inputs| !inputs.is_empty()) else {
        return catalog;
    };
    let allows_transforms = crate::ceo_contracts::allows_derived_sources(inputs);
    // Fixed-input graph syntax cannot introduce new file readers, code
    // execution or side effects. Keep complete root and eligible transform
    // schemas, rather than spending context on unusable source operations.
    if let Some(tools) = catalog["tools"].as_array_mut() {
        tools.retain(|tool| {
            attached.iter().any(|input| input["tool"] == tool["name"])
                || (allows_transforms
                    && tool["read_only"] == true
                    && tool["deterministic"] == true
                    && tool["data_input_fields"]
                        .as_array()
                        .is_some_and(|fields| !fields.is_empty()))
        });
    }
    catalog["planning_view"] = json!({"mode":if allows_transforms {"fixed_inputs_and_pure_transforms"} else {"attached_templates"},"scope":"Prompt metadata only. Complete retained tool schemas; attached roots/templates and eligible transforms. Does not change installed tools, policy, schemas or execution authority."});
    catalog
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand_factored(
        value: &Value,
        definitions: &Value,
        generated: &std::collections::BTreeSet<String>,
    ) -> Value {
        if let Some(key) = value["$ref"]
            .as_str()
            .and_then(|r| r.strip_prefix("#/$defs/"))
        {
            if generated.contains(key) {
                assert_eq!(value.as_object().unwrap().len(), 1);
                return expand_factored(&definitions[key], definitions, generated);
            }
        }
        match value {
            Value::Object(fields) => fields
                .iter()
                .map(|(key, child)| (key.clone(), expand_factored(child, definitions, generated)))
                .collect(),
            Value::Array(values) => Value::Array(
                values
                    .iter()
                    .map(|child| expand_factored(child, definitions, generated))
                    .collect(),
            ),
            _ => value.clone(),
        }
    }

    #[test]
    fn factored_catalog_restores_every_original_tool_contract_and_existing_reference() {
        let original = prompt_view(catalog(), &json!([]));
        let encoded = factor_repeated_schemas(original.clone());
        let generated = encoded["$defs"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|name| original["$defs"].get(*name).is_none())
            .cloned()
            .collect::<std::collections::BTreeSet<_>>();
        assert!(!generated.is_empty());
        let mut restored = expand_factored(&encoded, &encoded["$defs"], &generated);
        for key in generated {
            restored["$defs"].as_object_mut().unwrap().remove(&key);
        }
        assert_eq!(restored, original);
        assert!(encoded.to_string().len() * 4 < original.to_string().len() * 3);
        println!(
            "Complete catalog bytes: original={}, factored={}",
            original.to_string().len(),
            encoded.to_string().len()
        );
    }

    #[test]
    fn schema_factoring_preserves_literal_data_scopes_and_boolean_contracts() {
        let long = "literal reference data ".repeat(40);
        let schema = json!({"type":"object","properties":{"item":{"type":"string","description":long}},"additionalProperties":false});
        let literal = json!({"const":{"example":schema.clone()},"enum":[{"example":schema.clone()}],"default":schema.clone()});
        let original = json!({"$defs":{"ceo_shared_schema_0":false},"tools":[
            {"name":"one","inputSchema":schema,"resultSchema":literal},
            {"name":"two","inputSchema":schema,"resultSchema":{"$id":"urn:scoped","properties":{"inner":schema}}},
            {"name":"three","inputSchema":false,"resultSchema":{"$ref":"#/$defs/ceo_shared_schema_0"}},
            {"name":"dialect","inputSchema":{"$schema":"https://json-schema.org/draft-04/schema#","properties":{"inner":schema}},"resultSchema":true}
        ]});
        let encoded = factor_repeated_schemas(original.clone());
        assert_eq!(encoded["tools"][0]["resultSchema"], literal);
        assert_eq!(
            encoded["tools"][1]["resultSchema"],
            original["tools"][1]["resultSchema"]
        );
        assert_eq!(encoded["tools"][2], original["tools"][2]);
        assert_eq!(encoded["tools"][3], original["tools"][3]);
        assert_eq!(encoded["$defs"]["ceo_shared_schema_0"], false);
        let generated = encoded["$defs"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|name| *name != "ceo_shared_schema_0")
            .cloned()
            .collect();
        assert_eq!(
            expand_factored(&encoded["tools"], &encoded["$defs"], &generated),
            original["tools"]
        );
        assert_eq!(
            factor_repeated_schemas(json!({"tools":[]})),
            json!({"tools":[]})
        );
    }
    fn roster_agent() -> crate::Agent {
        serde_json::from_value(json!({"id":"Fixture Gent","assignment":"Generic item research",
            "planner":{"provider":"local","model":"Configured planner","url":null,"key_env":null,
                "path":"models/PRIVATE_PLANNER.gguf","context_tokens":8192,"local_final_tokens":512},
            "worker":{"provider":"azure","model":"Configured worker","url":"https://fixture.openai.azure.com/PRIVATE_ENDPOINT",
                "key_env":"PRIVATE_CREDENTIAL_REFERENCE","path":"PRIVATE_RUNTIME_PATH","adapter":null}})).unwrap()
    }
    #[test]
    fn actor_models_preserve_public_api_fields_without_exposing_private_configuration() {
        let agent = roster_agent();
        agent.planner.validate().unwrap();
        agent.worker.validate().unwrap();
        let before = serde_json::to_value(&agent).unwrap();
        let roster = actor_models(&[agent]);
        assert_eq!(
            json!(roster),
            json!([{"id":"Fixture Gent","specialty":"Generic item research",
            "planner_provider":"local","planner_model":"Configured planner",
            "worker_provider":"azure","worker_model":"Configured worker"}])
        );
        assert!(!json!(roster).to_string().contains("PRIVATE_"));
        assert_eq!(before["worker"]["key_env"], "PRIVATE_CREDENTIAL_REFERENCE");
        assert!(ACTOR_MODEL_SCOPE.contains("not performance"));
        assert!(ACTOR_MODEL_SCOPE.contains("local-only policy"));
    }
    #[test]
    fn actor_models_reflect_loaded_changes_without_reordering_or_selecting_a_route() {
        let first = roster_agent();
        let mut second = first.clone();
        second.id = "Another Gent".into();
        let mut agents = vec![first, second];
        let original = actor_models(&agents);
        assert_eq!(original.len(), 2);
        assert_eq!(original[0]["id"], "Fixture Gent");
        assert_eq!(original[1]["id"], "Another Gent");
        agents[0].worker = agents[0].planner.clone();
        agents[0].worker.model = "Replacement configured worker".into();
        agents[0].worker.validate().unwrap();
        let changed = actor_models(&agents);
        assert_eq!(changed[0]["worker_model"], "Replacement configured worker");
        assert_eq!(changed[0]["worker_provider"], "local");
        assert_eq!(changed[1], original[1]);
        assert_eq!(original[0]["worker_model"], "Configured worker");
    }
    #[test]
    fn owner_scope_filters_staffing_metadata_without_changing_the_native_catalog() {
        let original = catalog();
        let allowed =
            std::collections::BTreeSet::from(["public_capture:page".into(), "image_review".into()]);
        let narrowed = within_tool_ceiling(tool_plan_view(original.clone()), &allowed);
        let tools = narrowed["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 2);
        assert_eq!(
            tools
                .iter()
                .find(|t| t["name"] == "public_capture")
                .unwrap()["operations"],
            json!(["page"])
        );
        assert_eq!(catalog(), original);
        assert!(
            within_tool_ceiling(original, &std::collections::BTreeSet::new())["tools"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
    #[test]
    fn company_catalog_preserves_native_tools_and_projects_existing_worker_contracts() {
        let native = gents_local_mcp::Registry::new().catalog();
        let company = catalog();
        for tool in native["tools"].as_array().unwrap() {
            assert!(company["tools"].as_array().unwrap().contains(tool));
        }
        assert_eq!(
            company["tools"].as_array().unwrap().len(),
            native["tools"].as_array().unwrap().len() + 7
        );
        let review = company["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "image_review")
            .unwrap();
        assert_eq!(review["read_only"], false);
        assert_eq!(review["deterministic"], false);
        assert_eq!(
            review["runtime_requirements"]["harness_owned_service"],
            true
        );
        assert_eq!(review["source"], "crates/harness/src/visual_review.rs");
        let prompt = prompt_view(company, &json!([]));
        let worker = crate::skills::capabilities_for_phase("worker").unwrap();
        for (name, read_only, fields) in [
            ("pdf_render", false, vec!["source", "output"]),
            ("pdf_inspect", true, vec!["path"]),
        ] {
            let descriptor = prompt["tools"]
                .as_array()
                .unwrap()
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap();
            let capability = worker.iter().find(|tool| tool["id"] == name).unwrap();
            assert_eq!(descriptor["description"], capability["contract"]);
            assert_eq!(descriptor["inputSchema"], capability["input_schema"]);
            assert_eq!(descriptor["read_only"], read_only);
            assert_eq!(descriptor["file_input_fields"], json!(fields));
        }
        assert!(prompt["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tool| tool["name"] == "image_review"));
        for name in ["web_search", "web_read", "source_read", "ask_user"] {
            let descriptor = prompt["tools"]
                .as_array()
                .unwrap()
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap();
            let capability = worker.iter().find(|tool| tool["id"] == name).unwrap();
            assert_eq!(descriptor["description"], capability["contract"]);
            assert_eq!(descriptor["inputSchema"], capability["input_schema"]);
            assert!(descriptor["inputSchema"].is_object());
            assert_eq!(descriptor["deterministic"], false);
            assert_eq!(descriptor["read_only"], name != "ask_user");
            assert!(!gents_local_mcp::Registry::new().contains(name));
        }
        for unreviewed in [
            "browser",
            "email_send",
            "shell",
            "source_patch",
            "model_download",
            "harness_restart",
        ] {
            assert!(!prompt["tools"]
                .as_array()
                .unwrap()
                .iter()
                .any(|tool| tool["name"] == unreviewed));
        }
    }

    #[test]
    fn broker_discovery_never_becomes_a_fixed_input_transform_or_exceeds_owner_scope() {
        let original = catalog();
        let allowed = std::collections::BTreeSet::from(["web_read".into(), "ask_user".into()]);
        let scoped = within_tool_ceiling(tool_plan_view(original.clone()), &allowed);
        assert_eq!(
            scoped["tools"]
                .as_array()
                .unwrap()
                .iter()
                .map(|tool| tool["name"].as_str().unwrap())
                .collect::<std::collections::BTreeSet<_>>(),
            std::collections::BTreeSet::from(["web_read", "ask_user"])
        );
        let graph = for_fixed_inputs(
            original,
            &json!([{"id":"rows","tool":"table_read_json","arguments":{"path":"source.json"}}]),
        );
        for name in ["web_search", "web_read", "source_read", "ask_user"] {
            assert!(!graph["tools"]
                .as_array()
                .unwrap()
                .iter()
                .any(|tool| tool["name"] == name));
        }
    }
    #[test]
    fn staffing_catalog_keeps_every_capability_without_copying_execution_schemas() {
        let original = catalog();
        let view = tool_plan_view(original.clone());
        assert_eq!(
            view["tools"].as_array().unwrap().len(),
            original["tools"].as_array().unwrap().len()
        );
        for (tool, full) in view["tools"]
            .as_array()
            .unwrap()
            .iter()
            .zip(original["tools"].as_array().unwrap())
        {
            for field in [
                "name",
                "description",
                "read_only",
                "deterministic",
                "external_effects",
                "file_input_fields",
            ] {
                assert_eq!(tool[field], full[field]);
            }
            assert_eq!(
                tool["operations"],
                json!(gents_local_mcp::contracts::operation_names(
                    &full["inputSchema"]
                ))
            );
            assert!(tool.get("inputSchema").is_none() && tool.get("resultSchema").is_none());
        }
        assert!(view.to_string().len() * 3 < original.to_string().len());
    }
    #[test]
    fn prompt_view_retains_all_complete_contracts_without_host_metadata() {
        let catalog = gents_local_mcp::Registry::new().catalog();
        let original = catalog.clone();
        let view = prompt_view(catalog.clone(), &json!([]));
        assert!(catalog.to_string().len() - view.to_string().len() > 7000);
        assert_eq!(
            view["tools"].as_array().unwrap().len(),
            catalog["tools"].as_array().unwrap().len()
        );
        for (prompt, native) in view["tools"]
            .as_array()
            .unwrap()
            .iter()
            .zip(catalog["tools"].as_array().unwrap())
        {
            for field in [
                "name",
                "description",
                "inputSchema",
                "read_only",
                "deterministic",
                "external_effects",
                "data_input_fields",
                "file_input_fields",
            ] {
                assert_eq!(prompt[field], native[field], "{field}");
            }
            let result = &prompt["resultSchema"];
            let result = result["$ref"].as_str().map_or(result, |reference| {
                view.pointer(reference.strip_prefix('#').unwrap()).unwrap()
            });
            assert_eq!(result, &native["resultSchema"]);
            assert!(prompt.get("source").is_none());
            assert!(prompt.get("runtime_requirements").is_none());
        }
        assert_eq!(
            view["tools"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|t| t["resultSchema"].get("$ref").is_some())
                .count(),
            2
        );
        assert_eq!(catalog, original);
        let inputs =
            json!([{"id":"rows","tool":"table_read_json","arguments":{"path":"source.json"}}]);
        assert_eq!(
            prompt_view(catalog, &inputs)["tools"],
            prompt_view(for_fixed_inputs(original, &inputs), &Value::Null)["tools"]
        );
    }
    #[test]
    fn retains_complete_registered_roots_and_only_graph_eligible_transforms() {
        let catalog = gents_local_mcp::Registry::new().catalog();
        let inputs = json!([{"id":"audio","tool":"audio_inspect","arguments":{"path":"a.wav","expected_sha256":"0".repeat(64)}}]);
        let view = for_fixed_inputs(catalog.clone(), &inputs);
        assert!(view.to_string().len() < catalog.to_string().len());
        assert!(view["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tool| tool["name"] == "audio_inspect"));
        for tool in view["tools"].as_array().unwrap() {
            assert!(
                tool["name"] == "audio_inspect"
                    || (tool["read_only"] == true
                        && tool["deterministic"] == true
                        && !tool["data_input_fields"].as_array().unwrap().is_empty())
            );
            assert!(catalog["tools"].as_array().unwrap().contains(tool));
        }
        assert_eq!(for_fixed_inputs(catalog.clone(), &json!([])), catalog);
        assert_eq!(for_fixed_inputs(catalog.clone(), &Value::Null), catalog);
    }

    #[test]
    fn attached_templates_hide_unusable_operations_without_rewriting_registered_schemas() {
        let catalog = gents_local_mcp::Registry::new().catalog();
        let inputs = json!([
            {"id":"rows","tool":"table_read_json","arguments":{"path":"data.json","expected_sha256":"0".repeat(64)}},
            {"id":"joined","tool":"table_join","derived_fields":["left_rows","right_rows"]},
            {"id":"summary","tool":"table_aggregate","derived_fields":["rows"]}
        ]);
        let view = for_fixed_inputs(catalog.clone(), &inputs);
        let tools = view["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 3);
        for tool in tools {
            assert!(inputs
                .as_array()
                .unwrap()
                .iter()
                .any(|input| input["tool"] == tool["name"]));
            assert!(catalog["tools"].as_array().unwrap().contains(tool));
        }
        assert_eq!(view["planning_view"]["mode"], "attached_templates");
        assert!(view.to_string().len() < catalog.to_string().len());
        for (key, value) in catalog.as_object().unwrap() {
            if key != "tools" {
                assert_eq!(&view[key], value);
            }
        }
    }
}
