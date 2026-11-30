//! Native offline ASR. Model choice is data; frozen owner ceilings and the
//! existing detached call, runtime lease and workspace remain authority.
use crate::{authority::Authority, Registry, Scope, ToolContext};
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use serde_json::{json, Value};
#[cfg(target_os = "macos")]
use std::path::Path;
use std::{collections::BTreeMap, path::PathBuf};
use uuid::Uuid;
pub(crate) mod lineage;

const CONFIG: &[u8] = include_bytes!("../../config/transcription.local.json");
#[cfg(target_os = "macos")]
const WORKER: &[u8] = include_bytes!("../media/transcribe.py");
const MAX_SOURCE: usize = 64 * 1024 * 1024;
pub(crate) const STAGES: [&str; 4] = [
    "decode_started",
    "model_loading",
    "inference_started",
    "inference_completed",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    version: u32,
    python: PathBuf,
    ffmpeg: PathBuf,
    profiles: BTreeMap<String, Profile>,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    engine: String,
    model: String,
    sha256: String,
    minimum_available_bytes: u64,
    maximum_audio_ms: u64,
}
fn config() -> Result<Config> {
    let config: Config = serde_json::from_slice(CONFIG)?;
    ensure!(
        config.version == 1 && !config.profiles.is_empty() && config.profiles.len() <= 16,
        "unsupported local transcription configuration"
    );
    for (id, profile) in &config.profiles {
        ensure!(
            !id.is_empty()
                && id.len() <= 64
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                && profile.engine == "whisper_cpu"
                && crate::service::integrity::is_sha256(&profile.sha256)
                && (1000..=180000).contains(&profile.maximum_audio_ms)
                && profile.minimum_available_bytes >= 1024 * 1024 * 1024,
            "invalid installed transcription profile"
        );
    }
    Ok(config)
}
fn model_path(profile: &Profile) -> Result<PathBuf> {
    let path = if let Some(relative) = profile.model.strip_prefix("~/") {
        PathBuf::from(
            std::env::var_os("HOME")
                .context("host HOME required for cached transcription model")?,
        )
        .join(relative)
    } else {
        PathBuf::from(&profile.model)
    };
    ensure!(
        path.is_absolute(),
        "transcription model requires a host-owned absolute path"
    );
    Ok(path)
}
pub fn models() -> Result<Value> {
    let config = config()?;
    Ok(
        json!({"profile_sha256":crate::digest(CONFIG),"profiles":config.profiles.iter().map(|(id,p)|
        json!({"model_id":id,"engine":p.engine,"checkpoint_sha256":p.sha256,
            "checkpoint_present":model_path(p).is_ok_and(|path|path.is_file()),
            "runtime_present":config.python.is_file() && config.ffmpeg.is_file(),
            "isolation_supported":cfg!(target_os="macos"),"maximum_audio_ms":p.maximum_audio_ms,
            "minimum_available_bytes":p.minimum_available_bytes})) .collect::<Vec<_>>(),
        "execution_authorized":false,"loads_models":false,"downloads":false,"provider_cost_usd":0}),
    )
}
pub(crate) fn allowance(db: &rusqlite::Connection, scope: &Scope, model: &str) -> Result<()> {
    let intake = crate::service::inference_allowance::approved_intake(db, &scope.owner, scope.run)?
        .context("transcription requires an owner-frozen call allowance")?;
    ensure!(intake["transcription_profile_sha256"] == crate::digest(CONFIG)
        && intake["allowed_transcription_models"].as_array().is_some_and(|ids|ids.iter().any(|id|id.as_str()==Some(model)))
        && crate::service::inference_allowance::limit(&intake)?.is_some(),
        "transcription requires owner-frozen allowed_transcription_models, transcription_profile_sha256 and max_model_calls");
    Ok(())
}
struct Prepared {
    #[cfg(target_os = "macos")]
    root: PathBuf,
    #[cfg(target_os = "macos")]
    config: Config,
    profile: Profile,
    #[cfg(target_os = "macos")]
    bytes: Vec<u8>,
    call: Uuid,
    revision: u64,
    approval: Option<String>,
    reservation: Value,
}
fn prepare(context: &ToolContext<'_>, args: &Value) -> Result<Prepared> {
    ensure!(
        cfg!(target_os = "macos"),
        "local transcription requires the installed macOS isolation adapter"
    );
    let config = config()?;
    let id = args["model_id"]
        .as_str()
        .context("transcription model ID required")?;
    let profile = config
        .profiles
        .get(id)
        .context("unknown installed transcription model ID")?
        .clone();
    allowance(context.db, context.scope, id)?;
    ensure!(
        args["duration_ms"]
            .as_u64()
            .is_some_and(|n| n <= profile.maximum_audio_ms),
        "requested audio window exceeds model profile ceiling"
    );
    crate::owner_inputs::require_new_destination(
        context,
        args["output"]
            .as_str()
            .context("new transcript path required")?,
        MAX_SOURCE,
    )?;
    let directory = crate::workspace::open(&context.authority.workspace(context.scope)?, false)?;
    let bytes = directory.read_bytes_complete(
        args["path"].as_str().context("source path required")?,
        MAX_SOURCE,
    )?;
    ensure!(
        !bytes.is_empty() && args["expected_sha256"] == crate::digest(&bytes),
        "audio/video source changed or is empty"
    );
    let call = std::env::var("GENTS_NATIVE_CALL_ID")
        .ok()
        .map(|id| Uuid::parse_str(&id))
        .transpose()?
        .unwrap_or_else(Uuid::new_v4);
    let approval = context.db.query_row(
        "SELECT approval FROM jobs WHERE run_id=?1",
        [context.scope.run.to_string()],
        |row| row.get(0),
    )?;
    #[cfg(target_os = "macos")]
    let root = crate::service::support_root()?;
    // Last preparation action: the surrounding detached transaction commits
    // this reservation with dispatch intent before any runtime/model work.
    let reservation = crate::service::inference_allowance::reserve_in(
        context.db,
        &context.scope.owner,
        context.scope.run,
        call,
        (&context.scope.actor, "audio_transcribe"),
    )?
    .context("approved transcription allowance missing")?;
    Ok(Prepared {
        #[cfg(target_os = "macos")]
        root,
        #[cfg(target_os = "macos")]
        config,
        profile,
        #[cfg(target_os = "macos")]
        bytes,
        call,
        revision: context.policy.revision,
        approval,
        reservation,
    })
}

impl Registry {
    pub(crate) fn call_transcription(
        &self,
        authority: &dyn Authority,
        scope: &Scope,
        args: Value,
    ) -> Result<Value> {
        use crate::service::detached::{Description, DetachedCall};
        let progress_args = args.clone();
        DetachedCall::new(self,authority,scope,"audio_transcribe",args,Description {
            domain:"local transcription",effect:"owner-budgeted offline ASR followed by new confined transcript publication",
            failure_reason:"transcription_not_committed",
        }).execute(prepare,|prepared|compute(prepared,&progress_args,|stage,elapsed| {
            let mut db = authority.open(scope)?;
            let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let policy=crate::governance::load(&tx,&scope.run.to_string())?.context("transcription policy removed")?;
            ensure!(policy.revision==prepared.revision,"transcription policy changed; inference stopped");
            policy.authorize(&scope.actor,"audio_transcribe",&progress_args)?;
            crate::contract_execution::check(self,authority,&tx,scope,&policy,"audio_transcribe",&progress_args)?;
            let (state,approval):(String,Option<String>)=tx.query_row("SELECT state,approval FROM jobs WHERE run_id=?1",[scope.run.to_string()],|row|Ok((row.get(0)?,row.get(1)?)))?;
            ensure!(matches!(state.as_str(),"approved"|"running") && approval==prepared.approval,"transcription approval/job changed; inference stopped");
            if let Some(stage)=stage {
                self.audit.record(&tx,scope.run,"native_inference_progress",&json!({"call_id":prepared.call,"actor":scope.actor,"phase":scope.phase,"tool":"audio_transcribe","arguments_sha256":crate::digest(&serde_json::to_vec(&progress_args)?),"model_id":progress_args["model_id"],"stage":stage,"elapsed_ms":elapsed,"policy_revision":policy.revision,"provider_cost_usd":0}))?;
            }
            tx.commit()?;
            Ok(())
        }), |context,args,prepared,result| finish(&self.persistence,context,args,prepared,result))
    }
}
fn finish(
    engine: &crate::repository::Engine,
    context: &ToolContext<'_>,
    args: &Value,
    prepared: &Prepared,
    mut result: Value,
) -> Result<Value> {
    allowance(
        context.db,
        context.scope,
        args["model_id"].as_str().unwrap(),
    )?;
    crate::owner_inputs::require_new_destination(
        context,
        args["output"].as_str().unwrap(),
        MAX_SOURCE,
    )?;
    let directory = crate::workspace::open(&context.authority.workspace(context.scope)?, false)?;
    ensure!(
        crate::digest(&directory.read_bytes_complete(args["path"].as_str().unwrap(), MAX_SOURCE)?)
            == args["expected_sha256"],
        "audio/video source changed during transcription"
    );
    let transcript = serde_json::to_vec(&result["transcript"])?;
    let parsed = crate::transcript::Transcript::from_json(&transcript)?;
    lineage::validate_window(args, &result, &parsed)?;
    ensure!(
        transcript.len() <= 1024 * 1024,
        "transcript exceeds retained text budget"
    );
    crate::safety::require_persistable(std::str::from_utf8(&transcript)?)?;
    let preview=parsed.segments.iter().take(2).map(|s|json!({"start_ms":s.start_ms,"end_ms":s.end_ms,"text":s.text.chars().take(240).collect::<String>()})).collect::<Vec<_>>();
    result
        .as_object_mut()
        .context("invalid ASR result")?
        .remove("transcript");
    result["tool"] = json!("audio_transcribe");
    result["call_id"] = json!(prepared.call);
    result["model_id"] = args["model_id"].clone();
    result["model_sha256"] = json!(prepared.profile.sha256);
    result["profile_sha256"] = json!(crate::digest(CONFIG));
    result["source_path"] = args["path"].clone();
    result["source_sha256"] = args["expected_sha256"].clone();
    result["start_ms"] = args["start_ms"].clone();
    result["requested_duration_ms"] = args["duration_ms"].clone();
    result["preview"] = json!(preview);
    result["segments"] = json!(parsed.segments.len());
    result["reservation"] = prepared.reservation.clone();
    result["model_calls"] = json!(1);
    result["provider_cost_usd"] = json!(0);
    result["source_text_accuracy_verified"] = json!(false);
    result["identity_verified"] = json!(false);
    result["generated_unverified"] = json!(true);
    result["untrusted_content"] = json!(true);
    result["timestamp_basis"] = json!("source_media_ms");
    let source = crate::public_capture::for_artifact(
        engine,
        context,
        args["path"].as_str().unwrap(),
        args["expected_sha256"].as_str().unwrap(),
        "public_media",
    )?
    .filter(|capture| {
        serde_json::from_str::<Value>(&capture.result_json)
            .is_ok_and(|v| v["kind"] == "media_download")
    });
    result["source_provenance_verified"] = json!(source.is_some());
    result["source_capture"] = source.map(|capture|json!({"actor":capture.actor,"capture_id":capture.id,"result_sha256":capture.result_sha})).unwrap_or(Value::Null);
    crate::safety::require_persistable(&result.to_string())?;
    crate::service::rpc::check_tool_frame(&json!({"value":result,"receipt":{}}))?;
    result["artifact"] = directory.create_bytes(args["output"].as_str().unwrap(), &transcript)?;
    lineage::retain(engine, context, args, &result)?;
    Ok(result)
}

#[cfg(not(target_os = "macos"))]
fn compute(
    _: &Prepared,
    _: &Value,
    _: impl FnMut(Option<&str>, u64) -> Result<()>,
) -> Result<Value> {
    anyhow::bail!("local transcription isolation is unavailable on this platform")
}

#[cfg(target_os = "macos")]
fn compute(
    prepared: &Prepared,
    args: &Value,
    mut progress: impl FnMut(Option<&str>, u64) -> Result<()>,
) -> Result<Value> {
    use crate::service::process_group::{Process, Watchdog};
    use std::{
        fs,
        io::{BufRead, BufReader, Read, Write},
        os::unix::{fs::PermissionsExt, process::CommandExt},
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    let _lease = crate::service::media_lease::acquire(&prepared.root)?;
    let memory = crate::host_memory::Snapshot::capture(&crate::host_memory::NativeMemoryProbe)?;
    ensure!(
        memory
            .effective_available_bytes
            .is_some_and(|n| n >= prepared.profile.minimum_available_bytes),
        "insufficient observed local memory for transcription"
    );
    let worker = prepared
        .root
        .join("mcp/media/transcribe.py")
        .canonicalize()?;
    ensure!(
        fs::read(&worker)? == WORKER
            && fs::read(prepared.root.join("config/transcription.local.json"))? == CONFIG,
        "transcription support differs from binary; rebuild required"
    );
    let python = prepared.config.python.canonicalize()?;
    let ffmpeg = prepared.config.ffmpeg.canonicalize()?;
    let model = model_path(&prepared.profile)?.canonicalize()?;
    let model_bytes = fs::metadata(&model)?.len();
    ensure!(
        model_bytes <= 2 * 1024 * 1024 * 1024,
        "transcription checkpoint exceeds bounded file size"
    );
    let hash = |path: &Path| -> Result<String> {
        use sha2::{Digest, Sha256};
        let mut file = fs::File::open(path)?;
        let mut hasher = Sha256::new();
        std::io::copy(&mut file, &mut hasher)?;
        Ok(format!("{:x}", hasher.finalize()))
    };
    ensure!(
        hash(&model)? == prepared.profile.sha256,
        "installed transcription checkpoint hash differs"
    );
    let python_sha = hash(&python)?;
    let ffmpeg_sha = hash(&ffmpeg)?;
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let scratch = Scratch(
        std::env::temp_dir()
            .canonicalize()?
            .join(format!("gents-transcription-{}", Uuid::new_v4())),
    );
    fs::create_dir(&scratch.0)?;
    fs::set_permissions(&scratch.0, fs::Permissions::from_mode(0o700))?;
    let source = scratch.0.join("source.bin");
    fs::write(&source, &prepared.bytes)?;
    let framework = python
        .parent()
        .and_then(Path::parent)
        .map(|prefix| prefix.join("Resources/Python.app/Contents/MacOS/Python"))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| python.clone())
        .canonicalize()?;
    let framework_sha = hash(&framework)?;
    let profile = sandbox_profile(&python, &framework, &ffmpeg, &model, &worker, &scratch.0)?;
    let payload = serde_json::to_vec(
        &json!({"model":model,"ffmpeg":ffmpeg,"input":source,"start_ms":args["start_ms"],"duration_ms":args["duration_ms"],"language":args["language"]}),
    )?;
    let mut command = Command::new("/usr/bin/sandbox-exec");
    command
        .args(["-p", &profile])
        .arg(&prepared.config.python)
        .args(["-I"])
        .arg(&worker)
        .current_dir(&scratch.0)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &scratch.0)
        .env("TMPDIR", &scratch.0)
        .env("NUMBA_CACHE_DIR", &scratch.0)
        .env("OMP_NUM_THREADS", "2")
        .env("HF_HUB_OFFLINE", "1")
        .env("TRANSFORMERS_OFFLINE", "1")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let mut child = Process(
        command
            .spawn()
            .context("isolated transcription runtime failed to start")?,
    );
    let watchdog = Watchdog::new(child.0.id() as i32)?;
    child
        .0
        .stdin
        .take()
        .context("transcription stdin missing")?
        .write_all(&payload)?;
    let stdout = child
        .0
        .stdout
        .take()
        .context("transcription stdout missing")?;
    let diagnostics = crate::service::process_output::drain_prefix(
        child
            .0
            .stderr
            .take()
            .context("transcription stderr missing")?,
        2048,
    );
    let (sender, receiver) = std::sync::mpsc::sync_channel(8);
    let reader = std::thread::spawn(move || -> Result<()> {
        let mut stream = BufReader::new(stdout.take(1024 * 1024 + 1));
        let mut total = 0;
        loop {
            let mut line = Vec::new();
            if stream.read_until(b'\n', &mut line)? == 0 {
                break;
            }
            total += line.len();
            ensure!(
                total <= 1024 * 1024,
                "transcription output exceeds byte budget"
            );
            let value: Value = serde_json::from_slice(&line)?;
            if sender.send(value).is_err() {
                break;
            }
        }
        Ok(())
    });
    let started = Instant::now();
    let stages = STAGES;
    let mut next = 0;
    let mut result = None;
    let status = loop {
        ensure!(
            started.elapsed() < Duration::from_secs(180),
            "local transcription deadline exceeded; reservation retained"
        );
        progress(None, started.elapsed().as_millis() as u64)?;
        match receiver.recv_timeout(Duration::from_millis(100)) {
            Ok(frame) if frame.get("event").is_some() => {
                ensure!(
                    next < stages.len() && frame["event"] == stages[next],
                    "invalid transcription event sequence"
                );
                let elapsed = frame["elapsed_ms"]
                    .as_u64()
                    .filter(|n| *n <= 180000)
                    .context("invalid ASR elapsed time")?;
                progress(Some(stages[next]), elapsed)?;
                next += 1;
            }
            Ok(frame) => {
                ensure!(result.is_none(), "multiple transcription responses");
                result = Some(frame);
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                if let Some(status) = child.0.try_wait()? {
                    break status;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    };
    drop(watchdog);
    reader
        .join()
        .map_err(|_| anyhow::anyhow!("ASR output reader failed"))??;
    let _ = crate::service::process_output::collect(diagnostics, "ASR diagnostics reader failed")?;
    let frame = result.context("local transcription returned no result")?;
    ensure!(
        status.success() && frame["ok"] == true && next == stages.len(),
        "local decode or transcription failed; no transcript accepted and reservation retained"
    );
    ensure!(
        hash(&model)? == prepared.profile.sha256
            && hash(&python)? == python_sha
            && hash(&framework)? == framework_sha
            && hash(&ffmpeg)? == ffmpeg_sha
            && fs::read(&worker)? == WORKER,
        "transcription runtime changed during execution"
    );
    let mut result = frame["result"].clone();
    let transcript =
        crate::transcript::Transcript::from_json(&serde_json::to_vec(&result["transcript"])?)?;
    lineage::validate_window(args, &result, &transcript)?;
    result["runtime"] = json!({"python_sha256":python_sha,"python_framework_sha256":framework_sha,"ffmpeg_sha256":ffmpeg_sha,"worker_sha256":crate::digest(WORKER),"network_denied":true,"device":"cpu","threads":2,"installed_packages_sealed":false});
    result["observed_available_bytes"] = json!(memory.effective_available_bytes);
    Ok(result)
}

#[cfg(target_os = "macos")]
fn sandbox_profile(
    python: &Path,
    framework: &Path,
    ffmpeg: &Path,
    model: &Path,
    worker: &Path,
    scratch: &Path,
) -> Result<String> {
    let literal = |path: &Path| -> Result<String> {
        Ok(serde_json::to_string(
            path.to_str().context("runtime path must be UTF-8")?,
        )?)
    };
    // Homebrew is trusted read-only runtime code. No home directory, source
    // workspace or networking is admitted. Only the selected checkpoint and
    // copied input are readable outside system/runtime paths.
    Ok(format!("(version 1)(deny default)(allow sysctl-read)(allow file-read-metadata)(allow mach-lookup)(allow file-read* (literal \"/\") (subpath \"/System\") (subpath \"/usr/lib\") (subpath \"/private/var/db/dyld\") (subpath \"/opt/homebrew\") (literal \"/dev/null\") (literal \"/dev/random\") (literal \"/dev/urandom\") (literal {}) (literal {}) (subpath {}))(allow file-write* (subpath {}) (literal \"/dev/null\"))(allow process-fork)(allow process-exec (literal {}) (literal {}) (literal {}))(allow signal (target same-sandbox))",literal(model)?,literal(worker)?,literal(scratch)?,literal(scratch)?,literal(python)?,literal(framework)?,literal(ffmpeg)?))
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    #[test]
    #[ignore = "explicit installed-runtime isolation probe, no model load"]
    fn interpreter_starts_but_unrelated_files_network_and_executables_are_denied() {
        use std::process::Command;
        let config = config().unwrap();
        let python = config.python.canonicalize().unwrap();
        let framework = python
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("Resources/Python.app/Contents/MacOS/Python");
        let scratch = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("gents-asr-boundary-{}", Uuid::new_v4()));
        std::fs::create_dir(&scratch).unwrap();
        let sentinel = scratch.with_extension("sentinel");
        std::fs::write(&sentinel, b"private sentinel, never returned").unwrap();
        let worker = crate::service::support_root()
            .unwrap()
            .join("mcp/media/transcribe.py");
        let model = model_path(config.profiles.values().next().unwrap()).unwrap();
        let profile = sandbox_profile(
            &python,
            &framework,
            &config.ffmpeg.canonicalize().unwrap(),
            &model,
            &worker,
            &scratch,
        )
        .unwrap();
        let program = format!(
            r#"import json,socket,subprocess
result={{}}
try:
 open({},'rb').read()
 result['unrelated_file_denied']=False
except PermissionError: result['unrelated_file_denied']=True
try:
 socket.create_connection(('127.0.0.1',9),timeout=1)
 result['network_denied']=False
except PermissionError: result['network_denied']=True
try:
 subprocess.run(['/usr/bin/true'],check=True)
 result['unrelated_exec_denied']=False
except PermissionError: result['unrelated_exec_denied']=True
print(json.dumps(result))
"#,
            serde_json::to_string(sentinel.to_str().unwrap()).unwrap()
        );
        let output = Command::new("/usr/bin/sandbox-exec")
            .args(["-p", &profile])
            .arg(&config.python)
            .args(["-I", "-S", "-c", &program])
            .env_clear()
            .env("HOME", &scratch)
            .env("TMPDIR", &scratch)
            .output()
            .unwrap();
        std::fs::remove_file(sentinel).unwrap();
        std::fs::remove_dir_all(scratch).unwrap();
        assert!(
            output.status.success(),
            "controlled interpreter startup failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            result,
            json!({"unrelated_file_denied":true,"network_denied":true,"unrelated_exec_denied":true})
        );
    }
}
