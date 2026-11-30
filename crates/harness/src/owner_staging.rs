//! Exact owner-source staging shared by typed input adapters. No agent dispatch.
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::path::Path;
use uuid::Uuid;
pub fn stage<T: AsRef<[u8]>>(
    root: &Path,
    company: &str,
    run: Uuid,
    retained: &[(Value, T)],
) -> Result<()> {
    let path =
        crate::company::scoped(root, company, &["runs", &run.to_string()])?.join("workspace");
    let workspace = gents_local_mcp::workspace::open(&path, true)?;
    let mut missing = vec![];
    for (m, text) in retained {
        ensure!(
            m["bytes"] == text.as_ref().len()
                && m["sha256"] == gents_local_mcp::digest(text.as_ref()),
            "source content differs from approved manifest"
        );
        let path = m["path"].as_str().context("missing source path")?;
        match workspace.read_bytes_complete(path, gents_local_mcp::service::document_worker::LIMIT)
        {
            Ok(actual) => ensure!(
                gents_local_mcp::digest(&actual) == m["sha256"] && actual.len() == m["bytes"],
                "workspace source conflicts with approved bytes; nothing overwritten"
            ),
            Err(e)
                if e.downcast_ref::<std::io::Error>()
                    .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
            {
                missing.push((path, text))
            }
            Err(e) => {
                return Err(e.context("source staging rejected; inspect workspace before retry"))
            }
        }
    }
    for (path, text) in missing {
        workspace.create_bytes(path, text.as_ref())?;
    }
    for (m, _) in retained {
        let actual = workspace.read_bytes_complete(
            m["path"].as_str().unwrap(),
            gents_local_mcp::service::document_worker::LIMIT,
        )?;
        ensure!(
            gents_local_mcp::digest(&actual) == m["sha256"] && actual.len() == m["bytes"],
            "staged source failed complete readback"
        );
    }
    Ok(())
}
