//! Owner-reviewable preparation from canonical CEO/judge records. No model,
//! job, grant or approval side effects; the browser never supplies architecture
//! identity, actor staffing or model pins here.
use super::{contracts::*, *};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub expected_revision: u64,
    pub architecture_assessment: Uuid,
    pub data_classification: DataClassification,
    #[serde(default)]
    pub artifact_bindings: Option<Vec<Value>>,
    #[serde(default)]
    pub model_access: Option<ModelAccess>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelAccess {
    pub max_model_calls: u64,
    #[serde(default)]
    pub allowed_vision_models: Vec<String>,
    #[serde(default)]
    pub vision_profile_sha256: Option<String>,
    #[serde(default)]
    pub allowed_transcription_models: Vec<String>,
    #[serde(default)]
    pub transcription_profile_sha256: Option<String>,
}
fn freeze_model_access(
    stages: &[crate::ceo_team::Stage],
    requested: Option<&ModelAccess>,
    choices: &Value,
    intake: &mut Value,
) -> Result<()> {
    let uses = |tool: &str| {
        stages
            .iter()
            .any(|stage| stage.tools.iter().any(|name| name == tool))
    };
    let Some(request) = requested else {
        ensure!(!uses("image_review") && !uses("audio_transcribe"),"choose owner-reviewed local model IDs and a finite call allowance for the selected model tools");
        return Ok(());
    };
    gents_local_mcp::service::inference_allowance::limit(
        &json!({"max_model_calls":request.max_model_calls}),
    )?;
    let mut frozen = json!({"max_model_calls":request.max_model_calls});
    for (kind, ids, sha, needed) in [
        (
            "vision",
            &request.allowed_vision_models,
            &request.vision_profile_sha256,
            uses("image_review"),
        ),
        (
            "transcription",
            &request.allowed_transcription_models,
            &request.transcription_profile_sha256,
            uses("audio_transcribe"),
        ),
    ] {
        ensure!(
            ids.len() <= 16
                && ids.iter().collect::<std::collections::BTreeSet<_>>().len() == ids.len(),
            "local model IDs must be bounded and unique"
        );
        ensure!(
            if needed {
                !ids.is_empty()
            } else {
                ids.is_empty() && sha.is_none()
            },
            "select local model ceilings only for the proposed model tools"
        );
        if !needed {
            continue;
        }
        let group = &choices[kind];
        ensure!(
            sha.as_deref()
                .is_some_and(gents_local_mcp::service::integrity::is_sha256)
                && sha.as_deref() == group["profile_sha256"].as_str(),
            "local model profile changed; refresh the owner review"
        );
        for id in ids {
            let profile = group["profiles"]
                .as_array()
                .and_then(|profiles| profiles.iter().find(|profile| profile["model_id"] == *id))
                .ok_or_else(|| anyhow::anyhow!("unknown configured local model ID"))?;
            let available = if kind == "vision" {
                cfg!(target_os = "macos") && profile["installed"] == true
            } else {
                profile["checkpoint_present"] == true
                    && profile["runtime_present"] == true
                    && profile["isolation_supported"] == true
            };
            ensure!(
                available,
                "selected local model/runtime unavailable; no download or cloud fallback"
            );
        }
        frozen[format!("allowed_{kind}_models")] = json!(ids);
        frozen[format!("{kind}_profile_sha256")] = group["profile_sha256"].clone();
    }
    intake
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!("intake must be an object"))?
        .extend(frozen.as_object().unwrap().clone());
    Ok(())
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NativeBinding {
    pub version: u32,
    pub planning_id: Uuid,
    pub planning_revision: u64,
    pub specification: TaskSpecification,
    pub blueprint_sha256: String,
    pub assessment_id: Uuid,
    pub assessment_sha256: String,
    pub policy_sha256: String,
    pub model_sha256: BTreeMap<String, String>,
}
fn pins(
    config: &crate::Config,
    stages: &[crate::ceo_team::Stage],
) -> Result<BTreeMap<String, String>> {
    let policy = config
        .planning_model_policy
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("owner-listed local model pins required"))?;
    policy.validate()?;
    stages
        .iter()
        .map(|stage| {
            let model = &config
                .agents
                .iter()
                .find(|a| a.id == stage.actor)
                .ok_or_else(|| anyhow::anyhow!("configured actor missing"))?
                .worker;
            ensure!(
                model.provider == "local" && model.adapter.is_none(),
                "only owner-pinned local workers may execute"
            );
            model.validate()?;
            let expected = digest(model)?;
            let mut candidate = None;
            for entry in &policy.candidates {
                if digest(&entry.model)? == expected {
                    ensure!(
                        candidate.is_none(),
                        "ambiguous owner-pinned worker configuration"
                    );
                    candidate = Some(entry);
                }
            }
            let candidate = candidate.ok_or_else(|| {
                anyhow::anyhow!("worker is not in the owner-pinned model catalog")
            })?;
            Ok((stage.actor.clone(), candidate.sha256.clone()))
        })
        .collect()
}
fn blueprint(
    config: &crate::Config,
    spec: &TaskSpecification,
    session: &Value,
) -> Result<Blueprint> {
    let installed = repositories::InstalledRepositories::new(config)?;
    CompanyFactory {
        architectures: &installed,
        agents: &installed,
        tools: &installed,
        compliance: &installed,
    }
    .compose(
        &PreviewRequest {
            expected_revision: session["revision"]
                .as_u64()
                .ok_or_else(|| anyhow::anyhow!("planning revision missing"))?,
            specification: spec.clone(),
        },
        session,
    )
}
fn native_policy(stages: &[crate::ceo_team::Stage]) -> Value {
    let mut grants = serde_json::Map::new();
    let mut prior = vec![];
    for stage in stages {
        let mut tools = stage.tools.clone();
        tools.push("finish".into());
        tools.sort();
        tools.dedup();
        grants.insert(
            stage.actor.clone(),
            json!({"tools":tools,"skills":[],"memory_from":prior}),
        );
        prior.push(stage.actor.clone());
    }
    json!({"revision":1,"master":stages[0].actor,"ceilings":grants,"grants":grants})
}
fn reasoning_policy(contract: &crate::coordination::program::Contract) -> Result<Value> {
    let controls = crate::coordination::admission::controls(contract)?;
    let mut grants = serde_json::Map::new();
    for role in &contract.roles {
        grants.insert(
            role.actor.clone(),
            json!({"tools":[],"skills":[],"memory_from":controls["handoff_from"][&role.actor]}),
        );
    }
    Ok(json!({"revision":1,"master":contract.roles[0].actor,"ceilings":grants,"grants":grants}))
}

pub fn prepare(
    root: &Path,
    company: &str,
    owner: &str,
    id: Uuid,
    config: &crate::Config,
    input: Value,
) -> Result<Value> {
    let request: Request = serde_json::from_value(input)?;
    let session = crate::ceo_planning::read(root, company, owner, id)?;
    ensure!(
        session["status"] == "ready" && session["revision"] == request.expected_revision,
        "review the current ready CEO revision"
    );
    let record =
        crate::architecture_review::read(root, company, owner, request.architecture_assessment)?;
    let coordination: Coordination =
        serde_json::from_value(record["recommendation"]["architecture"].clone())?;
    crate::architecture_review::validate_selected(
        &record,
        id,
        request.expected_revision,
        &session["proposal"],
        coordination,
    )?;
    let policy = config
        .planning_model_policy
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("local model policy missing"))?;
    ensure!(
        record["models"]["policy_sha256"] == policy.digest()?,
        "architecture model policy changed"
    );
    let stages = crate::ceo_team::parse(&session["proposal"])?;
    ensure!(
        session["messages"].is_array(),
        "planning conversation missing"
    );
    let messages = crate::ceo_planning::requirement_messages(&session)
        .map(|m| {
            m["message"]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| anyhow::anyhow!("invalid user message"))
        })
        .collect::<Result<Vec<_>>>()?;
    ensure!(!messages.is_empty(), "user task missing");
    // Preserve newlines and indentation: whitespace may be task data/code.
    let objective = messages.join("\n\n");
    let criteria: Vec<String> =
        serde_json::from_value(session["proposal"]["definition_of_done"].clone())?;
    let mut required = stages
        .iter()
        .flat_map(|s| s.tools.iter().cloned())
        .collect::<Vec<_>>();
    required.sort();
    required.dedup();
    let specification=TaskSpecification{version:1,objective:objective.clone(),inputs:vec!["Exact retained user planning conversation".into()],outputs:vec!["Deliverable specified by the frozen CEO definition of done".into()],definition_of_done:criteria.clone(),exclusions:vec!["Paid or remote inference, unapproved network access, downloads, credential disclosure, cross-company access, shell and source promotion".into()],coordination,data_classification:request.data_classification,control_profiles:vec!["local_baseline".into()],required_capabilities:required};
    let models = pins(config, &stages)?;
    let (mut intake, blueprint, policy) = if stages.iter().all(|s| s.tools.is_empty()) {
        ensure!(
            request.artifact_bindings.as_ref().is_none_or(Vec::is_empty),
            "reasoning cannot silently drop artifact checks"
        );
        for field in ["source_inputs", "source_files", "owned_invocations"] {
            ensure!(
                session[field].is_null() || session[field].as_array().is_some_and(Vec::is_empty),
                "attached native inputs need an explicitly tool-enabled plan"
            );
        }
        let prepared = preparation::prepare(
            root,
            company,
            owner,
            id,
            config,
            json!(preparation::Request {
                expected_revision: request.expected_revision,
                specification,
                input: json!({"user_conversation":messages}),
                model_sha256: models,
                max_delegations: stages.len().saturating_sub(1).clamp(1, 4),
                peer_rounds: 1,
                architecture_assessment: Some(request.architecture_assessment)
            }),
        )?;
        let contract: crate::coordination::program::Contract =
            serde_json::from_value(prepared["intake_patch"]["coordination_contract"].clone())?;
        (
            prepared["intake_patch"].clone(),
            prepared["blueprint"].clone(),
            reasoning_policy(&contract)?,
        )
    } else {
        ensure!(
            coordination == Coordination::Ordered,
            "tool-enabled hub/peer execution is not installed; no substitution"
        );
        let built = blueprint(config, &specification, &session)?;
        ensure!(
            built.gaps.is_empty(),
            "factory tool or control requirements need review"
        );
        let binding = NativeBinding {
            version: 1,
            planning_id: id,
            planning_revision: request.expected_revision,
            specification: specification.clone(),
            blueprint_sha256: digest(&built)?,
            assessment_id: request.architecture_assessment,
            assessment_sha256: digest(&record)?,
            policy_sha256: policy.digest()?,
            model_sha256: models,
        };
        (
            json!({"idea":objective,"acceptance":criteria.join("\n"),"exclusions":specification.exclusions.join("\n"),"budget_usd":0,"deliverable_type":"agent","ceo_planning_id":id,"ceo_planning_revision":request.expected_revision,"artifact_bindings":request.artifact_bindings.unwrap_or_else(||session["proposed_artifact_bindings"].as_array().cloned().unwrap_or_default()),"native_factory_binding":binding}),
            json!(built),
            native_policy(&stages),
        )
    };
    intake["timeline"] = json!("Approved local task until complete, blocked or cancelled");
    intake["company_signer"] = json!("Local operator browser approval");
    intake["provider_signer"] = json!("Gents company");
    intake["ceo_plan"] = session["proposal"].clone();
    freeze_model_access(
        &stages,
        request.model_access.as_ref(),
        &crate::planning_catalog::model_choices(root)?,
        &mut intake,
    )?;
    if let Some(program) = crate::coordination::admission::from_intake(&intake)? {
        intake["reasoning_acceptance"] = json!(crate::coordination::review::contract::select(
            config, &program
        )?);
    }
    let mut draft = json!({"task":intake["idea"],"criteria":criteria,"planning_mode":session["planning_mode"],"intake":intake,"policy":policy});
    if session["owned_invocations"]
        .as_array()
        .is_some_and(|v| !v.is_empty())
    {
        draft["expected_owned_invocations"] = session["owned_invocations"].clone();
    }
    Ok(
        json!({"draft":draft,"blueprint":blueprint,"architecture_assessment":record,"candidate_only":!intake["coordination_contract"].is_null() && intake["reasoning_acceptance"].is_null(),"owner_review_required":true,"execution_authorized":false,"scope":"Factory composition and frozen review only. No job, permission, approval, inference, task completion or compliance certification."}),
    )
}

pub fn validate_frozen(intake: &Value) -> Result<()> {
    let Some(encoded) = intake.get("native_factory_binding") else {
        return Ok(());
    };
    let binding: NativeBinding = serde_json::from_value(encoded.clone())?;
    super::validate(&binding.specification)?;
    ensure!(
        binding.version == 1
            && binding.specification.coordination == Coordination::Ordered
            && intake["coordination_contract"].is_null()
            && intake["factory_binding"].is_null()
            && intake["ceo_planning_id"] == binding.planning_id.to_string()
            && intake["ceo_planning_revision"] == binding.planning_revision
            && intake["idea"] == binding.specification.objective
            && intake["acceptance"] == binding.specification.definition_of_done.join("\n")
            && intake["exclusions"] == binding.specification.exclusions.join("\n"),
        "native factory binding differs from reviewed task"
    );
    let stages = crate::ceo_team::parse(&intake["ceo_plan"])?;
    ensure!(
        binding.model_sha256.len() == stages.len()
            && stages.iter().all(|stage| binding
                .model_sha256
                .get(&stage.actor)
                .is_some_and(|hash| crate::coordination::program::hash(hash))),
        "native factory staffing or model pins differ from the frozen plan"
    );
    for hash in [
        &binding.blueprint_sha256,
        &binding.assessment_sha256,
        &binding.policy_sha256,
    ] {
        ensure!(
            crate::coordination::program::hash(hash),
            "invalid factory identity"
        );
    }
    Ok(())
}
pub fn validate_execution(
    root: &Path,
    company: &str,
    owner: &str,
    config: &crate::Config,
    intake: &Value,
) -> Result<()> {
    validate_frozen(intake)?;
    let Some(encoded) = intake.get("native_factory_binding") else {
        return Ok(());
    };
    let binding: NativeBinding = serde_json::from_value(encoded.clone())?;
    let session = crate::ceo_planning::read(root, company, owner, binding.planning_id)?;
    ensure!(
        session["status"] == "ready"
            && session["revision"] == binding.planning_revision
            && session["proposal"] == intake["ceo_plan"],
        "factory plan changed since owner review"
    );
    let record = crate::architecture_review::read(root, company, owner, binding.assessment_id)?;
    crate::architecture_review::validate_selected(
        &record,
        binding.planning_id,
        binding.planning_revision,
        &session["proposal"],
        Coordination::Ordered,
    )?;
    ensure!(
        digest(&record)? == binding.assessment_sha256
            && config
                .planning_model_policy
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("model policy missing"))?
                .digest()?
                == binding.policy_sha256,
        "factory architecture or model policy changed"
    );
    let built = blueprint(config, &binding.specification, &session)?;
    let stages = crate::ceo_team::parse(&session["proposal"])?;
    ensure!(
        built.gaps.is_empty()
            && digest(&built)? == binding.blueprint_sha256
            && pins(config, &stages)? == binding.model_sha256,
        "factory repository snapshot changed"
    );
    for stage in stages {
        let model = &config
            .agents
            .iter()
            .find(|a| a.id == stage.actor)
            .ok_or_else(|| anyhow::anyhow!("frozen worker no longer configured"))?
            .worker;
        crate::model_artifact::verify(
            root,
            model
                .path
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("local worker missing"))?,
            &binding.model_sha256[&stage.actor],
        )
        .map_err(anyhow::Error::msg)?;
    }
    Ok(())
}

#[cfg(test)]
mod model_access_tests {
    use super::*;
    fn stages(tools: Vec<&str>) -> Vec<crate::ceo_team::Stage> {
        vec![crate::ceo_team::Stage {
            actor: "Reader".into(),
            task: "Review evidence".into(),
            tools: tools.into_iter().map(str::to_owned).collect(),
            acceptance: vec!["Unverified observations only".into()],
        }]
    }
    fn choices() -> Value {
        json!({"vision":{"profile_sha256":"a".repeat(64),"profiles":[{"model_id":"vision-fixture","installed":true}]},"transcription":{"profile_sha256":"b".repeat(64),"profiles":[{"model_id":"speech-fixture","checkpoint_present":true,"runtime_present":true,"isolation_supported":true}]}})
    }
    fn request() -> Value {
        json!({"max_model_calls":8,"allowed_vision_models":["vision-fixture"],"vision_profile_sha256":"a".repeat(64),"allowed_transcription_models":["speech-fixture"],"transcription_profile_sha256":"b".repeat(64)})
    }
    #[test]
    fn legacy_non_model_plans_and_explicit_call_limits_remain_separate() {
        let mut intake = json!({"idea":"unchanged"});
        freeze_model_access(&stages(vec!["files:read"]), None, &json!({}), &mut intake).unwrap();
        assert_eq!(intake, json!({"idea":"unchanged"}));
        let request: ModelAccess = serde_json::from_value(json!({"max_model_calls":2})).unwrap();
        freeze_model_access(
            &stages(vec!["files:read"]),
            Some(&request),
            &json!({}),
            &mut intake,
        )
        .unwrap();
        assert_eq!(intake, json!({"idea":"unchanged","max_model_calls":2}));
        assert!(
            freeze_model_access(&stages(vec!["image_review"]), None, &choices(), &mut intake)
                .is_err()
        );
    }
    #[test]
    fn rejected_model_choices_do_not_partially_change_frozen_intake() {
        for change in [
            json!({"max_model_calls":0}),
            json!({"max_model_calls":1025}),
            json!({"allowed_vision_models":[]}),
            json!({"allowed_vision_models":["unknown"]}),
            json!({"allowed_transcription_models":["speech-fixture","speech-fixture"]}),
            json!({"transcription_profile_sha256":"c".repeat(64)}),
        ] {
            let mut raw = request();
            raw.as_object_mut()
                .unwrap()
                .extend(change.as_object().unwrap().clone());
            let request: ModelAccess = serde_json::from_value(raw).unwrap();
            let mut intake = json!({"idea":"unchanged"});
            assert!(freeze_model_access(
                &stages(vec!["image_review", "audio_transcribe"]),
                Some(&request),
                &choices(),
                &mut intake
            )
            .is_err());
            assert_eq!(intake, json!({"idea":"unchanged"}));
        }
    }
    #[test]
    #[cfg(target_os = "macos")]
    fn exact_selected_profiles_and_limit_are_frozen_without_selecting_a_model() {
        let request: ModelAccess = serde_json::from_value(request()).unwrap();
        let mut intake = json!({"idea":"unchanged"});
        freeze_model_access(
            &stages(vec!["image_review", "audio_transcribe"]),
            Some(&request),
            &choices(),
            &mut intake,
        )
        .unwrap();
        assert_eq!(
            intake,
            json!({"idea":"unchanged","max_model_calls":8,"allowed_vision_models":["vision-fixture"],"vision_profile_sha256":"a".repeat(64),"allowed_transcription_models":["speech-fixture"],"transcription_profile_sha256":"b".repeat(64)})
        );
        let mut unavailable = choices();
        unavailable["transcription"]["profiles"][0]["runtime_present"] = json!(false);
        assert!(freeze_model_access(
            &stages(vec!["image_review", "audio_transcribe"]),
            Some(&request),
            &unavailable,
            &mut json!({})
        )
        .is_err());
        assert!(freeze_model_access(
            &stages(vec!["image_review"]),
            Some(&request),
            &choices(),
            &mut json!({})
        )
        .is_err());
    }
}
