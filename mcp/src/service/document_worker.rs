//! Owned deterministic byte worker. Input/output paths never enter Python.
//! The host retains descriptor-relative I/O, publication and transaction policy.
#[cfg(target_os = "macos")]
use anyhow::Context;
use anyhow::{ensure, Result};
use serde_json::Value;
#[cfg(target_os = "macos")]
use std::path::PathBuf;
pub const LIMIT: usize = 8 * 1024 * 1024;
pub fn table_format(path: &str) -> Result<String> {
    let extension = std::path::Path::new(path)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    ensure!(
        matches!(extension.as_str(), "csv" | "xlsx"),
        "only .csv and .xlsx documents are supported"
    );
    Ok(extension)
}
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(DIGITS[(byte >> 4) as usize] as char);
        text.push(DIGITS[(byte & 15) as usize] as char);
    }
    text
}
pub fn unhex(text: &str) -> Result<Vec<u8>> {
    ensure!(
        text.len() <= LIMIT * 2 && text.len().is_multiple_of(2),
        "document output exceeds byte budget"
    );
    fn digit(c: u8) -> Result<u8> {
        match c {
            b'0'..=b'9' => Ok(c - b'0'),
            b'a'..=b'f' => Ok(c - b'a' + 10),
            _ => anyhow::bail!("invalid document output encoding"),
        }
    }
    text.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| Ok((digit(pair[0])? << 4) | digit(pair[1])?))
        .collect()
}
#[cfg(not(target_os = "macos"))]
pub fn transform(_: &Value) -> Result<Value> {
    anyhow::bail!("document worker currently requires macOS isolation; no unsandboxed fallback")
}
pub fn transform_image(request: &Value) -> Result<Value> {
    run(
        request,
        "mcp/documents/image_worker.py",
        include_bytes!("../../documents/image_worker.py"),
    )
}
#[cfg(target_os = "macos")]
pub fn transform(request: &Value) -> Result<Value> {
    run(
        request,
        "mcp/documents/worker.py",
        include_bytes!("../../documents/worker.py"),
    )
}
#[cfg(not(target_os = "macos"))]
fn run(_: &Value, _: &str, _: &[u8]) -> Result<Value> {
    anyhow::bail!("local byte worker requires an installed isolation adapter")
}
#[cfg(target_os = "macos")]
fn run(request: &Value, script: &str, expected: &[u8]) -> Result<Value> {
    use super::process_group::{Process, Watchdog};
    use std::{
        io::Write,
        os::unix::{fs::PermissionsExt, process::CommandExt},
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let scratch = Scratch(
        std::env::temp_dir()
            .canonicalize()?
            .join(format!("gents-document-{}", uuid::Uuid::new_v4())),
    );
    std::fs::create_dir(&scratch.0)?;
    std::fs::set_permissions(&scratch.0, std::fs::Permissions::from_mode(0o700))?;
    let root = super::support_root()?;
    let worker = root.join(script).canonicalize()?;
    ensure!(
        std::fs::read(&worker)? == expected,
        "document worker source differs from the current binary; rebuild before execution"
    );
    let python = root.join(".venv-inference/bin/python");
    ensure!(python.is_file(),"document Python environment missing; install config/item-evidence-requirements.txt into .venv-inference");
    let executable = python.canonicalize()?;
    for path in [&worker, &executable] {
        ensure!(
            path.metadata()?.permissions().mode() & 0o022 == 0,
            "document runtime must be owner-controlled"
        );
    }
    let prefix = Command::new(&python)
        .args(["-I", "-c", "import sys; print(sys.base_prefix)"])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()?;
    ensure!(
        prefix.status.success() && prefix.stdout.len() < 4096,
        "document Python runtime inspection failed"
    );
    let prefix = PathBuf::from(std::str::from_utf8(&prefix.stdout)?.trim()).canonicalize()?;
    let quote = |path: &std::path::Path| -> Result<String> {
        Ok(serde_json::to_string(
            path.to_str()
                .context("document runtime path is not UTF-8")?,
        )?)
    };
    let profile=format!("(version 1)(deny default)(allow sysctl-read)(allow file-read-metadata)(allow mach-lookup)(allow file-read* (literal \"/\") (subpath \"/System\") (subpath \"/usr/lib\") (subpath \"/private/var/db/dyld\") (literal \"/dev/null\") (literal \"/dev/random\") (literal \"/dev/urandom\") (literal \"/etc/apache2/mime.types\") (literal \"/private/etc/apache2/mime.types\") (subpath {}) (subpath {}) (literal {}) (subpath {}))(allow file-write* (subpath {}) (literal \"/dev/null\"))(allow process-exec (literal {}) (literal {}))(allow signal (target same-sandbox))",quote(&root.join(".venv-inference"))?,quote(&prefix)?,quote(&worker)?,quote(&scratch.0)?,quote(&scratch.0)?,quote(&python)?,quote(&executable)?);
    let payload = serde_json::to_vec(request)?;
    ensure!(
        payload.len() <= 18 * 1024 * 1024,
        "document request exceeds process byte budget"
    );
    let mut command = Command::new("/usr/bin/sandbox-exec");
    command
        .args(["-p", &profile])
        .arg(&python)
        .arg("-I")
        .arg(&worker)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("TMPDIR", &scratch.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let mut child = Process(command.spawn().context("document runtime unavailable")?);
    let watchdog = Watchdog::new(child.0.id() as i32)?;
    let mut input = child.0.stdin.take().context("document stdin unavailable")?;
    let writer = std::thread::spawn(move || input.write_all(&payload));
    let stdout = super::process_output::drain_prefix(
        child
            .0
            .stdout
            .take()
            .context("document stdout unavailable")?,
        18 * 1024 * 1024,
    );
    let stderr = super::process_output::drain_prefix(
        child
            .0
            .stderr
            .take()
            .context("document stderr unavailable")?,
        2048,
    );
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.0.try_wait()? {
            break status;
        }
        ensure!(
            started.elapsed() < Duration::from_secs(20),
            "document worker deadline exceeded"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    drop(watchdog);
    writer
        .join()
        .map_err(|_| anyhow::anyhow!("document input writer failed"))??;
    let (output, truncated) =
        super::process_output::collect(stdout, "document output reader failed")?;
    let _ = super::process_output::collect(stderr, "document error reader failed")?;
    ensure!(
        status.success() && !truncated,
        "document worker failed; inspect local runtime installation and input bounds"
    );
    let response: Value =
        serde_json::from_slice(&output).context("document worker returned an invalid response")?;
    if script == "mcp/documents/worker.py"
        && response["ok"] == false
        && response["error_code"] == "csv_sheet_selector"
    {
        anyhow::bail!("document request rejected: CSV has no worksheets; omit sheet");
    }
    ensure!(
        response["ok"] == true,
        "document request rejected: invalid bounded workbook, row or operation"
    );
    Ok(response["result"].clone())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::run;
    use serde_json::json;

    #[test]
    fn foreign_worker_rejections_never_forward_child_messages_or_table_codes() {
        let root =
            std::env::temp_dir().join(format!("gents-document-rejection-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let script = root.join("probe.py");
        let source = b"import json,sys\nprint(json.dumps(json.load(sys.stdin)))\n";
        std::fs::write(&script, source).unwrap();
        for code in [json!("csv_sheet_selector"), json!("unknown"), json!(null)] {
            let error = run(
                &json!({"ok":false,"error":"never-echo-this-fixture-message","error_code":code}),
                script.to_str().unwrap(),
                source,
            )
            .unwrap_err();
            assert_eq!(
                error.to_string(),
                "document request rejected: invalid bounded workbook, row or operation"
            );
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn byte_worker_denies_unrelated_files_network_and_child_processes() {
        let root =
            std::env::temp_dir().join(format!("gents-document-probe-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let private = root.join("private.txt");
        std::fs::write(&private, "synthetic isolation fixture").unwrap();
        let script = root.join("probe.py");
        let source = br#"import errno,json,pathlib,socket,subprocess,sys
request=json.load(sys.stdin)
checks={
    'read':lambda:pathlib.Path(request['private']).read_bytes(),
    'write':lambda:pathlib.Path(request['private']).write_bytes(b'changed'),
    'network':lambda:socket.create_connection(('127.0.0.1',9),timeout=0.2),
    'process':lambda:subprocess.run(['/bin/sh','-c','exit 0'],check=True),
}
result={}
for name,action in checks.items():
    try:
        action()
        result[name]=False
    except OSError as error:
        result[name]=error.errno in (errno.EACCES,errno.EPERM)
print(json.dumps({'ok':True,'result':result}))
"#;
        std::fs::write(&script, source).unwrap();
        let outcome = run(
            &json!({"private": private}),
            script.to_str().unwrap(),
            source,
        );
        let untouched = std::fs::read_to_string(&private).unwrap();
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(untouched, "synthetic isolation fixture");
        assert_eq!(
            outcome.unwrap(),
            json!({"read":true,"write":true,"network":true,"process":true})
        );
    }
}
