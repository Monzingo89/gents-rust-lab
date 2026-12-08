//! Phase-scoped, read-only skill repository. Skills constrain a model call;
//! they never expand tool permissions or override the approved task.
use crate::contracts::{EmbeddedContracts, ToolContracts};
use anyhow::{bail, Result};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SkillRole {
    Planner,
    Worker,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    version: String,
    status: String,
    roles: Vec<SkillRole>,
    path: String,
    #[serde(default = "global_domain")]
    domain: String,
}

fn global_domain() -> String {
    "global".into()
}

#[derive(Deserialize)]
struct Catalog {
    skills: Vec<Entry>,
}

pub trait SkillRepository {
    fn for_role(&self, role: SkillRole) -> Result<Vec<Value>>;
}

pub trait CapabilityRepository {
    fn for_role(&self, role: SkillRole) -> Result<Vec<Value>>;
}

pub struct EmbeddedSkillRepository;

impl EmbeddedSkillRepository {
    fn body(id: &str) -> Result<&'static str> {
        Ok(match id {
            "inventory-read" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/inventory-read/SKILL.md"),
            "inventory-write" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/inventory-write/SKILL.md"),
            "inventory-row-delete" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/inventory-row-delete/SKILL.md"),
            "item-checkpoints" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/item-checkpoints/SKILL.md"),
            "public-item-capture" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/public-item-capture/SKILL.md"),
            "public-captions" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/public-captions/SKILL.md"),
            "public-video-download" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/public-video-download/SKILL.md"),
            "local-transcription" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/local-transcription/SKILL.md"),
            "local-visual-review" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/local-visual-review/SKILL.md"),
            "source-onboarding" => include_str!(
                "../../docs/companies/we-need-getns-llc/shared-skills/approved/source-onboarding/SKILL.md"
            ),
            "timestamped-media-evidence" => include_str!(
                "../../docs/companies/we-need-getns-llc/shared-skills/approved/timestamped-media-evidence/SKILL.md"
            ),
            "identifier-reconciliation" => include_str!(
                "../../docs/companies/we-need-getns-llc/shared-skills/approved/identifier-reconciliation/SKILL.md"
            ),
            "independent-verification" => include_str!(
                "../../docs/companies/we-need-getns-llc/shared-skills/approved/independent-verification/SKILL.md"
            ),
            "fetch-web-content" => include_str!(
                "../../docs/companies/we-need-getns-llc/shared-skills/approved/fetch-web-content/SKILL.md"
            ),
            "local-code-repair" => include_str!(
                "../../docs/companies/we-need-getns-llc/shared-skills/approved/local-code-repair/SKILL.md"
            ),
            "document-workflow" => include_str!(
                "../../docs/companies/we-need-getns-llc/shared-skills/approved/document-workflow/SKILL.md"
            ),
            "security-governance" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/security-governance/SKILL.md"),
            "finance-reconciliation" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/finance-reconciliation/SKILL.md"),
            "hr-model-assessment" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/hr-model-assessment/SKILL.md"),
            "it-runtime-operations" => include_str!("../../docs/companies/we-need-getns-llc/shared-skills/approved/it-runtime-operations/SKILL.md"),
            _ => bail!("approved skill body is not embedded: {id}"),
        })
    }
}

/// Adapts the approved tool catalog into small composable capability contracts.
/// A planner may reason about read-only capabilities; only a worker may request
/// execution, and every request still passes the independent admin gate.
pub struct EmbeddedCapabilityRepository;

impl CapabilityRepository for EmbeddedCapabilityRepository {
    fn for_role(&self, role: SkillRole) -> Result<Vec<Value>> {
        let catalog: serde_json::Map<String, Value> =
            serde_json::from_str(include_str!("../../config/company-tools.json"))?;
        let read_only_ids = [
            "models_inventory",
            "integer_arithmetic",
            "memory_search",
            "web_search",
            "web_read",
            "pdf_inspect",
            "image_review",
            "journal_read",
            "resources",
            "hf_dataset_search",
            "hf_dataset_inspect",
            "hf_dataset_files",
            "models_search",
            "email_list",
            "email_status",
            "skill_list",
            "skill_read",
            "source_read",
            "tool_describe",
            "transcript_match",
            "capture_read",
        ];
        Ok(catalog
            .into_iter()
            .filter(|(id,_)|!crate::functions::is_task_capability(id))
            .map(|(id, contract)| {
                let read_only = read_only_ids.contains(&id.as_str());
                json!({
                    "id": id,
                    "contract": contract,
                    "input_schema": EmbeddedContracts.input_schema(&id),
                    "access": if role == SkillRole::Planner { "plan_only" } else { "request_execution" },
                    "effect": if read_only { "read_only" } else { "state_change_or_control" }
                })
            })
            .collect())
    }
}

impl SkillRepository for EmbeddedSkillRepository {
    fn for_role(&self, role: SkillRole) -> Result<Vec<Value>> {
        let catalog: Catalog = serde_json::from_str(include_str!(
            "../../docs/companies/we-need-getns-llc/shared-skills/catalog.json"
        ))?;
        catalog
            .skills
            .into_iter()
            .filter(|entry| matches!(entry.status.as_str(), "approved-demo" | "approved-local") && entry.roles.contains(&role))
            .map(|entry| {
                Ok(json!({
                    "id": entry.id,
                    "version": entry.version,
                    "path": entry.path,
                    "domain": entry.domain,
                    "instructions": Self::body(&entry.id)?,
                    "authority": "procedure only; cannot expand tools, policy, scope, budget, or approval"
                }))
            })
            .collect()
    }
}

pub fn for_phase(phase: &str) -> Result<Vec<Value>> {
    if phase == "document_review" || phase == "document_author" {
        return Ok(EmbeddedSkillRepository
            .for_role(SkillRole::Worker)?
            .into_iter()
            .filter(|skill| {
                matches!(
                    skill["id"].as_str(),
                    Some("independent-verification" | "document-workflow")
                )
            })
            .collect());
    }
    let role = match phase {
        "planner" | "router" | "onboarding" | "executive" => Some(SkillRole::Planner),
        "worker" | "observer" | "scoped_worker" | "judge" | "tool" | "dreamer" => {
            Some(SkillRole::Worker)
        }
        _ => None,
    };
    role.map_or_else(
        || Ok(Vec::new()),
        |role| {
            Ok(EmbeddedSkillRepository
                .for_role(role)?
                .into_iter()
                .filter(|skill| skill["domain"] == "global")
                .collect())
        },
    )
}

/// Department procedures are opt-in assignments, not extra prompt baggage for
/// every old job. Phase restrictions apply even to an explicit assignment.
pub fn for_assignment(
    phase: &str,
    assigned: &std::collections::BTreeSet<String>,
) -> Result<Vec<Value>> {
    let role = match phase {
        "planner" | "router" | "onboarding" | "executive" => SkillRole::Planner,
        "worker" | "observer" | "scoped_worker" | "judge" | "tool" | "dreamer" => SkillRole::Worker,
        _ => {
            return Ok(for_phase(phase)?
                .into_iter()
                .filter(|skill| skill["id"].as_str().is_some_and(|id| assigned.contains(id)))
                .collect())
        }
    };
    Ok(EmbeddedSkillRepository
        .for_role(role)?
        .into_iter()
        .filter(|skill| skill["id"].as_str().is_some_and(|id| assigned.contains(id)))
        .collect())
}

pub fn capabilities_for_phase(phase: &str) -> Result<Vec<Value>> {
    let role = match phase {
        "planner" | "router" | "onboarding" | "executive" => Some(SkillRole::Planner),
        "worker" | "judge" | "tool" | "dreamer" => Some(SkillRole::Worker),
        _ => None,
    };
    role.map_or_else(
        || Ok(Vec::new()),
        |role| EmbeddedCapabilityRepository.for_role(role),
    )
}

/// Stable identity of a compiled tool contract, independent of actor grants.
/// Current authorization is checked separately at retrieval and execution.
pub fn capability_hash(capability: &Value) -> String {
    crate::digest(json!({"id":capability["id"],"contract":capability["contract"],"input_schema":capability["input_schema"]}).to_string().as_bytes())
}

pub fn describe_capability(phase: &str, name: &str) -> Result<Value> {
    let mut capability = capabilities_for_phase(phase)?
        .into_iter()
        .find(|capability| capability["id"] == name)
        .ok_or_else(|| anyhow::anyhow!("capability is not available in this phase"))?;
    capability["contract_sha256"] = json!(capability_hash(&capability));
    Ok(capability)
}

/// Role prompt projection, after current policy filtering. Discovery keeps
/// returning the complete compiled contract; its hash identifies that original,
/// while this input schema describes only the supplied operation grants.
pub fn scope_capability_inputs(capabilities: &mut Vec<Value>) {
    capabilities.retain_mut(|capability| {
        let Some(grants) = capability["granted_operations"].as_array() else {
            return true; // Legacy/ungoverned caller; no policy was supplied.
        };
        let allowed = grants
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        let action = capability["id"].as_str().unwrap_or_default().to_owned();
        let canonical_hash = capability["contract_sha256"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| capability_hash(capability));
        let original = capability["input_schema"].clone();
        if !crate::contracts::restrict_input(capability.get_mut("input_schema"), &action, &allowed)
        {
            return false;
        }
        if capability["input_schema"] != original {
            capability["contract_sha256"] = json!(canonical_hash);
        }
        true
    });
}

/// Large catalogs are discovery indexes, not copies of every invocation schema.
/// Keep current grants/metadata explicit and retrieve complete canonical
/// contracts through the existing native tool. Without that grant, retain the
/// full contracts and let normal context admission reject an oversized packet.
pub fn compact_capabilities(capabilities: &mut [Value]) -> Option<Value> {
    if serde_json::to_vec(capabilities).ok()?.len() <= 16_000
        || !capabilities
            .iter()
            .any(|capability| capability["id"] == "tool_describe")
    {
        return None;
    }
    for capability in capabilities
        .iter_mut()
        .filter(|capability| capability["id"] != "tool_describe")
    {
        let hash = capability["contract_sha256"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| capability_hash(capability));
        let preview = capability["contract"]
            .as_str()?
            .chars()
            .take(160)
            .collect::<String>();
        let encoding = if capability["input_schema"].is_object() {
            "arguments"
        } else {
            "arguments_json"
        };
        let fields = capability.as_object_mut()?;
        fields.remove("contract");
        fields.remove("input_schema");
        fields.insert("contract_preview".into(), json!(preview));
        fields.insert("contract_sha256".into(), json!(hash));
        fields.insert("arguments_encoding".into(), json!(encoding));
    }
    Some(
        json!({"mode":"on_demand_contracts","retrieve":{"action":"tool_describe","arguments":{"name":"<capability id>"}},
        "rule":"contract_preview is a discovery excerpt. Retrieve the complete contract and input schema when needed, or use its retained matching contract_sha256. Use arguments_encoding for calls. Current grants and native validation still apply; metadata grants no permission."}),
    )
}
/// Angular execution is unavailable without a frozen owner contract. Keep its
/// schema out of unrelated legacy prompts; the native catalog and backend
/// authorization remain independent and unchanged.
pub fn scope_sdk_capabilities(capabilities: &mut Vec<Value>, intake: &Value) {
    let angular = intake["angular_check_contracts"]
        .as_array()
        .is_some_and(|c| !c.is_empty());
    capabilities.retain(|c| c["id"] != "angular_check" || angular);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assigned_prompt_inputs_match_the_decoder_and_keep_canonical_discovery() {
        let original = capabilities_for_phase("worker").unwrap();
        let mut scoped = original
            .iter()
            .filter(|capability| {
                matches!(
                    capability["id"].as_str(),
                    Some("item_batch" | "table_document" | "image_asset" | "finish")
                )
            })
            .cloned()
            .collect::<Vec<_>>();
        let allowed = [
            "item_batch:create",
            "table_document:read",
            "image_asset:crop",
            "finish",
        ]
        .map(str::to_owned)
        .into();
        for capability in &mut scoped {
            capability["granted_operations"] = json!(allowed);
        }
        let before = serde_json::to_vec(&scoped).unwrap().len();
        scope_capability_inputs(&mut scoped);
        let after = serde_json::to_vec(&scoped).unwrap().len();
        let mut decoder = crate::contracts::operator_schema(&[]);
        crate::contracts::restrict_actions(&mut decoder, &allowed);
        for capability in &scoped {
            let name = capability["id"].as_str().unwrap();
            let direct = decoder["oneOf"]
                .as_array()
                .unwrap()
                .iter()
                .find(|choice| choice["properties"]["action"]["const"] == name)
                .unwrap();
            assert_eq!(
                capability["input_schema"],
                direct["properties"]["arguments"]
            );
            let canonical = describe_capability("worker", name).unwrap();
            if name != "finish" {
                assert_eq!(capability["contract_sha256"], canonical["contract_sha256"]);
            }
            assert_eq!(capability["contract"], canonical["contract"]);
        }
        assert_eq!(capabilities_for_phase("worker").unwrap(), original);
        let once = scoped.clone();
        scope_capability_inputs(&mut scoped);
        assert_eq!(scoped, once);
        assert!(after < before);
        println!(
            "{}",
            json!({"scope":"four compiled capability prompt schemas; no model/token measurement","before_bytes":before,"scoped_bytes":after})
        );
    }
    #[test]
    fn scoped_contract_hashes_survive_catalog_compaction_without_changing_retrieval() {
        let mut capabilities = capabilities_for_phase("worker").unwrap();
        for capability in &mut capabilities {
            let id = capability["id"].as_str().unwrap();
            capability["granted_operations"] = json!([match id {
                "files" => "files:read",
                "item_batch" => "item_batch:create",
                id => id,
            }]);
        }
        scope_capability_inputs(&mut capabilities);
        assert!(compact_capabilities(&mut capabilities).is_some());
        for capability in capabilities.iter().filter(|c| c["id"] != "tool_describe") {
            let canonical =
                describe_capability("worker", capability["id"].as_str().unwrap()).unwrap();
            assert_eq!(capability["contract_sha256"], canonical["contract_sha256"]);
        }
    }
    #[test]
    fn prompt_input_projection_keeps_broad_legacy_and_opaque_shapes() {
        let canonical = describe_capability("worker", "item_batch").unwrap();
        let mut broad = canonical.clone();
        broad["granted_operations"] = json!(["item_batch", "item_batch:create"]);
        let opaque =
            json!({"id":"extension","input_schema":null,"granted_operations":["extension:read"]});
        let mut values = vec![canonical, broad, opaque];
        let original = values.clone();
        scope_capability_inputs(&mut values);
        assert_eq!(values, original);
        let mut denied = describe_capability("worker", "item_batch").unwrap();
        denied["granted_operations"] = json!(["item_batch:unregistered"]);
        let mut values = vec![denied];
        scope_capability_inputs(&mut values);
        assert!(values.is_empty());
    }
    #[test]
    fn large_discovery_index_retains_ids_grants_and_retrievable_exact_contracts() {
        let original = capabilities_for_phase("worker").unwrap();
        let mut index = original.clone();
        index[0]["granted_operations"] = json!(["example:read"]);
        let view = compact_capabilities(&mut index).unwrap();
        assert_eq!(view["mode"], "on_demand_contracts");
        assert_eq!(index.len(), original.len());
        assert_eq!(index[0]["granted_operations"], json!(["example:read"]));
        let before = serde_json::to_vec(&original).unwrap().len();
        let after = serde_json::to_vec(&index).unwrap().len();
        println!(
            "{}",
            json!({"scope":"compiled worker capability metadata bytes; no model/token measurement","capabilities":index.len(),"full_bytes":before,"index_bytes":after})
        );
        assert!(
            after < 28_000 && after * 3 < before * 2,
            "catalog bytes {before} -> {after}"
        );
        for (full, short) in original.iter().zip(&index) {
            for field in ["id", "access", "effect"] {
                assert_eq!(full[field], short[field]);
            }
            if full["id"] == "tool_describe" {
                assert_eq!(full, short);
                continue;
            }
            assert!(short.get("contract").is_none() && short.get("input_schema").is_none());
            let fetched = describe_capability("worker", full["id"].as_str().unwrap()).unwrap();
            assert_eq!(short["contract_sha256"], fetched["contract_sha256"]);
            for field in ["id", "contract", "input_schema", "access", "effect"] {
                assert_eq!(full[field], fetched[field]);
            }
            assert_eq!(
                short["arguments_encoding"],
                if full["input_schema"].is_object() {
                    "arguments"
                } else {
                    "arguments_json"
                }
            );
        }
        let mut without_retrieval = original
            .iter()
            .filter(|c| c["id"] != "tool_describe")
            .cloned()
            .collect::<Vec<_>>();
        let untouched = without_retrieval.clone();
        assert!(compact_capabilities(&mut without_retrieval).is_none());
        assert_eq!(without_retrieval, untouched);
        let mut narrow = original
            .into_iter()
            .filter(|c| matches!(c["id"].as_str(), Some("tool_describe" | "files")))
            .collect::<Vec<_>>();
        let full = narrow.clone();
        assert!(compact_capabilities(&mut narrow).is_none());
        assert_eq!(narrow, full);
        assert!(describe_capability("admin", "files").is_err());
        assert!(describe_capability("worker", "invented").is_err());
    }
    #[test]
    fn unrelated_prompts_do_not_advertise_unavailable_angular_execution() {
        let mut capabilities = capabilities_for_phase("worker").unwrap();
        assert!(capabilities.iter().any(|c| c["id"] == "angular_check"));
        let mut scoped = capabilities.clone();
        scope_sdk_capabilities(
            &mut scoped,
            &json!({"angular_check_contracts":[{"actor":"Author"}]}),
        );
        assert_eq!(scoped.len(), capabilities.len());
        scope_sdk_capabilities(&mut capabilities, &json!({}));
        assert!(!capabilities.iter().any(|c| c["id"] == "angular_check"));
        assert!(capabilities.iter().any(|c| c["id"] == "files"));
    }

    #[test]
    fn department_skills_are_assigned_without_expanding_old_job_context() {
        let assigned = std::collections::BTreeSet::from([
            "security-governance".into(),
            "finance-reconciliation".into(),
            "hr-model-assessment".into(),
            "it-runtime-operations".into(),
        ]);
        for phase in ["planner", "worker", "executive"] {
            assert_eq!(for_assignment(phase, &assigned).unwrap().len(), 4);
            assert!(for_phase(phase)
                .unwrap()
                .iter()
                .all(|skill| skill["domain"] == "global"));
        }
        assert!(for_assignment("admin", &assigned).unwrap().is_empty());
        assert_eq!(for_assignment("observer", &assigned).unwrap().len(), 4);
        assert!(capabilities_for_phase("observer").unwrap().is_empty());
        assert!(for_assignment("worker", &std::collections::BTreeSet::new())
            .unwrap()
            .is_empty());
    }

    #[test]
    fn skills_are_phase_scoped_and_never_cross_assigned() {
        let planners = for_phase("planner").unwrap();
        let workers = for_phase("worker").unwrap();
        assert_eq!(planners.len(), 4);
        assert_eq!(planners[0]["id"], "source-onboarding");
        assert_eq!(workers.len(), 6);
        assert!(workers
            .iter()
            .all(|skill| skill["id"] != "source-onboarding"));
        assert!(for_phase("admin").unwrap().is_empty());
        assert!(for_phase("executive")
            .unwrap()
            .iter()
            .any(|skill| skill["id"] == "document-workflow"));
        assert!(capabilities_for_phase("executive")
            .unwrap()
            .iter()
            .any(|capability| capability["id"] == "pdf_render"
                && capability["access"] == "plan_only"));
        assert_eq!(for_phase("document_review").unwrap().len(), 2);
        assert!(capabilities_for_phase("document_review")
            .unwrap()
            .is_empty());
        assert!(capabilities_for_phase("planner")
            .unwrap()
            .iter()
            .all(|capability| capability["access"] == "plan_only"));
        assert!(capabilities_for_phase("planner")
            .unwrap()
            .iter()
            .any(|capability| capability["id"] == "shell" && capability["access"] == "plan_only"));
        assert_eq!(
            capabilities_for_phase("worker").unwrap().len(),
            serde_json::from_str::<serde_json::Map<String, Value>>(include_str!(
                "../../config/company-tools.json"
            ))
            .unwrap()
            .keys()
            .filter(|id| !crate::functions::is_task_capability(id))
            .count()
        );
        assert!(capabilities_for_phase("worker")
            .unwrap()
            .iter()
            .all(|c| !crate::functions::is_task_capability(c["id"].as_str().unwrap())));
    }
}
