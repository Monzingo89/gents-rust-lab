//! Configured multimodal choices; discovery neither loads nor admits a model.
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::Path};
const CONFIG: &[u8] = include_bytes!("../../config/vision.local.json");
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub model_id: String,
    pub model: String,
    pub projector: String,
    pub sha256: String,
    pub projector_sha256: String,
    pub image_tokens: u32,
    pub context_tokens: u32,
    pub minimum_available_bytes: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    version: u32,
    default_model_id: String,
    profiles: BTreeMap<String, Profile>,
}
fn catalog() -> Result<Catalog> {
    let catalog: Catalog = serde_json::from_slice(CONFIG)?;
    ensure!(
        catalog.version == 1
            && (1..=16).contains(&catalog.profiles.len())
            && catalog.profiles.contains_key(&catalog.default_model_id),
        "invalid configured vision catalog"
    );
    for (id, p) in &catalog.profiles {
        ensure!(
            !id.is_empty()
                && id.len() <= 100
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                && !p.model_id.is_empty()
                && p.model_id.len() <= 200
                && crate::service::integrity::is_sha256(&p.sha256)
                && crate::service::integrity::is_sha256(&p.projector_sha256)
                && p.context_tokens == 16384
                && (256..=2048).contains(&p.image_tokens)
                && p.minimum_available_bytes >= 1024 * 1024 * 1024,
            "invalid configured vision profile"
        );
        for path in [&p.model, &p.projector] {
            ensure!(
                !Path::new(path).is_absolute()
                    && path.ends_with(".gguf")
                    && !path.contains('\\')
                    && Path::new(path)
                        .components()
                        .all(|part| matches!(part, std::path::Component::Normal(_))),
                "vision artifact must be relative to models"
            );
        }
    }
    Ok(catalog)
}
pub fn digest() -> String {
    crate::digest(CONFIG)
}
pub fn select(id: Option<&str>) -> Result<(String, Profile)> {
    let mut catalog = catalog()?;
    let id = id.unwrap_or(&catalog.default_model_id).to_owned();
    let profile = catalog
        .profiles
        .remove(&id)
        .context("unknown configured vision model_id")?;
    Ok((id, profile))
}
pub fn discover(root: &Path) -> Result<Value> {
    let catalog = catalog()?;
    Ok(
        json!({"profile_sha256":digest(),"legacy_default_model_id":catalog.default_model_id,
        "profiles":catalog.profiles.iter().map(|(id,p)|json!({"model_id":id,"label":p.model_id,"model_sha256":p.sha256,"projector_sha256":p.projector_sha256,"installed":root.join("models").join(&p.model).is_file() && root.join("models").join(&p.projector).is_file(),"context_tokens":p.context_tokens,"image_tokens":p.image_tokens,"minimum_available_bytes":p.minimum_available_bytes})).collect::<Vec<_>>(),
        "loads_models":false,"execution_authorized":false,"provider_cost_usd":0}),
    )
}
/// An explicit new selection never acquires legacy default-model authority.
pub fn admit(intake: &Value, args: &Value, profile_id: &str) -> Result<()> {
    if args.get("model_id").is_some()
        || intake.get("allowed_vision_models").is_some()
        || intake.get("vision_profile_sha256").is_some()
    {
        ensure!(args["model_id"].as_str()==Some(profile_id) && intake["vision_profile_sha256"]==digest()
            && intake["allowed_vision_models"].as_array().is_some_and(|ids|ids.iter().any(|id|id.as_str()==Some(profile_id)))
            && crate::service::inference_allowance::limit(intake)?.is_some(),"explicit vision model selection requires an owner-frozen allowed model, vision profile digest and model-call limit");
        let expected = args["expected_sha256"]
            .as_object()
            .context("explicit vision selection requires expected_sha256 for every image")?;
        let paths = args["paths"]
            .as_array()
            .context("vision image paths required")?;
        ensure!(
            expected.len() == paths.len()
                && paths
                    .iter()
                    .all(|path| path.as_str().is_some_and(|p| expected
                        .get(p)
                        .and_then(Value::as_str)
                        .is_some_and(crate::service::integrity::is_sha256))),
            "pin exactly the selected vision images"
        );
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_choice_requires_owner_ceiling_and_all_image_hashes_without_breaking_legacy_default()
    {
        let (id, _) = select(None).unwrap();
        let legacy = json!({"paths":["page.png"],"question":"visible evidence"});
        assert!(admit(&json!({}), &legacy, &id).is_ok());
        let mut args = legacy.clone();
        args["model_id"] = json!(id);
        assert!(admit(&json!({}), &args, &id).is_err());
        let intake = json!({"allowed_vision_models":[id],"vision_profile_sha256":digest(),"max_model_calls":1});
        assert!(admit(&intake, &args, &id).is_err());
        args["expected_sha256"] = json!({"page.png":"a".repeat(64)});
        assert!(admit(&intake, &args, &id).is_ok());
        args["expected_sha256"]["other.png"] = json!("a".repeat(64));
        assert!(admit(&intake, &args, &id).is_err());
        assert!(admit(&intake, &legacy, &id).is_err());
        assert!(select(Some("model-supplied-path")).is_err());
    }
}
