//! Explicit installed split-GGUF profile. Does not select models or confer grants.
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Shard {
    path: String,
    bytes: u64,
    sha256: String,
}
#[derive(Deserialize)]
struct Profile {
    shards: Vec<Shard>,
}

pub async fn arguments(
    root: &Path,
    path: &Path,
    binary: &Path,
    pins: &crate::model_pins::ModelPins,
) -> Result<Vec<String>> {
    let profile: Profile =
        serde_json::from_str(include_str!("../../../config/qwen4-35b-a3b.json"))?;
    if path != root.join(&profile.shards[0].path) {
        return Ok(vec![]);
    }
    let help = tokio::process::Command::new(binary)
        .env_clear()
        .envs(crate::runtime_environment::allowed(std::env::vars_os()))
        .arg("--help")
        .output()
        .await
        .context("inspect SSD-offload runtime")?;
    ensure!(
        help.status.success(),
        "SSD-offload runtime help probe failed"
    );
    let help = format!(
        "{}{}",
        String::from_utf8_lossy(&help.stdout),
        String::from_utf8_lossy(&help.stderr)
    );
    for flag in ["--load-mode", "--lazy-mode", "--override-tensor", "--jinja"] {
        ensure!(
            help.split_whitespace().any(|word| word == flag),
            "Qwen4 requires llama.cpp with {flag}; no eager-memory fallback"
        );
    }
    verify_shards(root, &profile, pins).await?;
    Ok([
        "--load-mode",
        "mmap",
        "--lazy-mode",
        "on",
        "--override-tensor",
        "per_layer_token_embd=CPU",
        "--jinja",
    ]
    .map(str::to_owned)
    .to_vec())
}

async fn verify_shards(
    root: &Path,
    profile: &Profile,
    pins: &crate::model_pins::ModelPins,
) -> Result<()> {
    // Every shard is checked on every admission. The shared service hashes on
    // a blocking worker only after a miss, and rechecks path/security metadata
    // on warm hits. A primary-file pin never substitutes for the Engram pin.
    for shard in &profile.shards {
        pins.verify_file(root, &shard.path, &shard.sha256).await?;
        ensure!(
            std::fs::metadata(root.join(&shard.path))?.len() == shard.bytes,
            "Qwen4 shard size changed"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn warm_split_identity_rejects_changed_companion_and_revoked_path_access() {
        let root = std::env::temp_dir().join(format!("gents-shard-pins-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("models/split")).unwrap();
        let profile = Profile {
            shards: [
                (&b"primary synthetic weights"[..], "primary.gguf"),
                (&b"synthetic Engram table"[..], "companion.gguf"),
            ]
            .into_iter()
            .map(|(bytes, name)| {
                let path = format!("models/split/{name}");
                std::fs::write(root.join(&path), bytes).unwrap();
                Shard {
                    path,
                    bytes: bytes.len() as u64,
                    sha256: gents_local_mcp::digest(bytes),
                }
            })
            .collect(),
        };
        let pins = crate::model_pins::ModelPins::default();
        verify_shards(&root, &profile, &pins).await.unwrap();
        verify_shards(&root, &profile, &pins).await.unwrap();
        let companion = root.join(&profile.shards[1].path);
        std::fs::write(&companion, b"changed Engram bytes!!").unwrap();
        assert!(verify_shards(&root, &profile, &pins).await.is_err());
        std::fs::write(&companion, b"synthetic Engram table").unwrap();
        verify_shards(&root, &profile, &pins).await.unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let directory = root.join("models/split");
            let mode = std::fs::metadata(&directory).unwrap().permissions().mode();
            std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o777)).unwrap();
            assert!(verify_shards(&root, &profile, &pins).await.is_err());
            std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        std::fs::remove_dir_all(&root).unwrap();
    }
}

#[cfg(test)]
mod live {
    use super::*;
    use serde_json::{json, Value};
    use std::sync::atomic::AtomicBool;

    #[tokio::test]
    #[ignore = "opt-in installed Qwen4: two real local calls and one governed native MCP arithmetic call; stop other model services first"]
    async fn qwen4_native_tool_round_trip() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let config: Value = serde_json::from_slice(
            &std::fs::read(root.join("config/company.qwen4.local.json")).unwrap(),
        )
        .unwrap();
        let mut model: crate::provider::Model =
            serde_json::from_value(config["admin_judge"].clone()).unwrap();
        model.local_final_tokens = Some(512);
        let company = format!("qwen4-tool-{}", uuid::Uuid::new_v4().simple());
        let run = uuid::Uuid::new_v4();
        let owner = "local-developer";
        let actor = "Qwen4 Tool Probe";
        let output = root.join("data/qwen4-integration").join(run.to_string());
        std::fs::create_dir_all(&output).unwrap();
        let task = "Use the native integer_arithmetic tool for id sample, values [812,40], subtract 7. Then return only its difference as the final summary. Do not calculate instead of calling the tool.";
        let criteria = json!({"task":task,"expected_native_difference":845,"max_model_calls":2,"max_tool_calls":1,"scope":"One synthetic tool protocol case, not general agent qualification"});
        std::fs::write(
            output.join("frozen-criteria.json"),
            serde_json::to_vec_pretty(&criteria).unwrap(),
        )
        .unwrap();
        let op = |body: Value| crate::company::operation(&root, &company, owner, &body).unwrap();
        op(json!({"op":"register","name":"Isolated Qwen4 native tool check"}));
        let state = op(
            json!({"op":"intake","run_id":run,"intake":{"idea":task,"acceptance":"Native arithmetic difference is 845; model final matches native receipt","exclusions":"No network, files, downloads or paid services","timeline":"Bounded local check","company_signer":"Local operator integration check","provider_signer":"Local harness","budget_usd":0,"max_model_calls":2}}),
        );
        let job = state["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|job| job["run_id"] == run.to_string())
            .unwrap();
        op(json!({"op":"approve","run_id":run,"digest":job["digest"]}));
        let access = json!({"tools":["integer_arithmetic","finish"],"skills":[],"memory_from":[]});
        op(
            json!({"op":"governance_install","run_id":run,"expected_revision":0,"policy":{"revision":1,"master":actor,"ceilings":{actor:access},"grants":{actor:access}}}),
        );
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let runtime = crate::runtime_pool::RuntimePool::serial_at_port(root.clone(), port).unwrap();
        let cancel = AtomicBool::new(false);
        let session = format!("{company}:{run}");
        let system = "COMPANY_OPERATOR: Return the assessment/proposal envelope. Select the next allowed action. Before any tool receipt, request integer_arithmetic with the exact requested inputs. After its receipt, choose finish with summary containing only the native difference. Never invent tool execution or alter the input. This is one bounded local tool check.";
        let first_input = json!({"task":task,"envelope":{"policy_revision":1},"role_capabilities":[{"id":"integer_arithmetic"},{"id":"finish"}],"tool_results":[]});
        let result = tokio::time::timeout(std::time::Duration::from_secs(360),async {
            let first = runtime.complete_scoped(&model,system,&first_input.to_string(),512,&cancel,&session).await?;
            let raw: Value = serde_json::from_str(&first.text)?;
            let proposal = crate::contracts::unassessed_proposal(&raw);
            ensure!(proposal["action"]=="integer_arithmetic","Qwen4 did not request the native tool");
            let args = crate::contracts::arguments(proposal)?;
            ensure!(args==json!({"calculations":[{"id":"sample","values":[812,40],"subtract":7}]}),"Qwen4 changed the frozen tool input");
            let scope = gents_local_mcp::Scope{company:company.clone(),owner:owner.into(),run,actor:actor.into(),phase:gents_local_mcp::Phase::Worker,expected_revision:Some(1)};
            let native = gents_local_mcp::client::invoke(&root,&scope,"integer_arithmetic",&args,&cancel).await?;
            std::fs::write(output.join("native-receipt.json"),serde_json::to_vec_pretty(&native)?)?;
            ensure!(native["ok"]==true && native["result"]["calculations"][0]["difference"]==845,"native MCP result mismatch: {native}");
            let mut second_input=first_input.clone();second_input["tool_results"]=json!([native.clone()]);
            let second = runtime.complete_scoped(&model,system,&second_input.to_string(),512,&cancel,&session).await?;
            let final_raw:Value=serde_json::from_str(&second.text)?;
            let final_proposal=crate::contracts::unassessed_proposal(&final_raw);
            ensure!(final_proposal["action"]=="finish" && final_proposal["summary"].as_str().is_some_and(|s|s.trim()=="845"),"Qwen4 final answer did not match native receipt: {final_proposal}");
            Ok::<_,anyhow::Error>(json!({"passed":true,"model_calls":2,"native_tool_calls":1,"first":first,"native":native,"second":second,"qualification":"Only this frozen synthetic arithmetic case; not broad MCP or native OpenAI tool_calls qualification"}))
        }).await;
        runtime.stop_owned().await;
        let report = match result {
            Ok(Ok(report)) => report,
            Ok(Err(error)) => json!({"passed":false,"error":format!("{error:#}")}),
            Err(_) => json!({"passed":false,"error":"360 second bounded check timed out"}),
        };
        std::fs::write(
            output.join("report.json"),
            serde_json::to_vec_pretty(&report).unwrap(),
        )
        .unwrap();
        println!("{}", json!({"passed":report["passed"],"evidence":output}));
        assert_eq!(report["passed"], true, "{report}");
    }
}
