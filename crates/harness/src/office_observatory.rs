//! Local-only operator aggregates. Never return resource IDs, log messages,
//! credentials, tenant names, paths, or the raw snapshot file.
use serde_json::{json, Map, Value};
use std::{
    io::Read,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const SNAPSHOT_MAX: u64 = 16 * 1024;
const STALE_MS: u64 = 26 * 60 * 60 * 1000;
const METRICS: [(&str, &str, bool); 7] = [
    ("azure_cost", "Azure Cost Management (month to date)", true),
    ("azure_resources", "Azure Resource Manager", false),
    ("exceptions", "Application Insights (last 24 hours)", false),
    (
        "app_insights",
        "Application Insights requests (last 24 hours)",
        false,
    ),
    ("subscriptions", "Operator-entered monthly USD total", true),
    (
        "foundry",
        "Azure Cognitive Services and ML resource inventory",
        false,
    ),
    ("analytics", "Azure analytics resource inventory", false),
];

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn safe_metrics(snapshot: &Value, now: u64) -> Value {
    let mut result = Map::new();
    for (key, source, money) in METRICS {
        let item = &snapshot[key];
        let date = item["observed_at"].as_u64().filter(|t| *t > 0 && *t <= now);
        let validated = date.and_then(|date| {
            if money {
                let currency = item["currency"].as_str()?;
                if currency.len() != 3 || !currency.bytes().all(|c| c.is_ascii_uppercase()) {
                    return None;
                }
                let amount = item["value"]
                    .as_f64()
                    .filter(|v| v.abs() <= 1_000_000_000_000.0)?;
                Some((date, json!({"amount":amount,"currency":currency})))
            } else {
                let value = item["value"].as_u64().filter(|v| *v <= 1_000_000_000)?;
                Some((date, json!(value)))
            }
        });
        let metric = match validated {
            Some((date, value)) => json!({
                "status": if now - date <= STALE_MS {"observed"} else {"stale"},
                "source":source,"value":value,"observed_at":date
            }),
            None => {
                json!({"status":"not_configured","source":source,"value":null,"observed_at":null})
            }
        };
        result.insert(key.into(), metric);
    }
    Value::Object(result)
}

fn read_snapshot(path: &Path) -> Value {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return Value::Null;
    };
    if !metadata.file_type().is_file() || metadata.len() > SNAPSHOT_MAX {
        return Value::Null;
    }
    // The reader sees only the documented operator-local aggregate file.
    // Strong validation below excludes any text or arbitrary nested payloads.
    let mut bytes = Vec::new();
    let Ok(file) = std::fs::File::open(path) else {
        return Value::Null;
    };
    if file.take(SNAPSHOT_MAX + 1).read_to_end(&mut bytes).is_err()
        || bytes.len() as u64 > SNAPSHOT_MAX
    {
        return Value::Null;
    }
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

async fn storage_available() -> Option<u64> {
    if !cfg!(unix) {
        return None;
    }
    let mut command = tokio::process::Command::new("/bin/df");
    command
        .args(["-Pk", "."])
        .env_clear()
        .env("LC_ALL", "C")
        .kill_on_drop(true);
    let output = tokio::time::timeout(Duration::from_secs(2), command.output())
        .await
        .ok()?
        .ok()?;
    if !output.status.success() || output.stdout.len() > 4096 {
        return None;
    }
    let rows = std::str::from_utf8(&output.stdout).ok()?;
    rows.lines()
        .nth(1)?
        .split_whitespace()
        .nth(3)?
        .parse::<u64>()
        .ok()?
        .checked_mul(1024)
}

pub async fn capture() -> Value {
    let (observation, storage) = tokio::join!(
        tokio::task::spawn_blocking(|| {
            let memory = gents_local_mcp::host_memory::Snapshot::capture(
                &gents_local_mcp::host_memory::NativeMemoryProbe,
            )
            .ok();
            (
                memory,
                read_snapshot(Path::new("data/observatory/snapshot.json")),
            )
        }),
        storage_available()
    );
    let (memory, snapshot) = observation.unwrap_or((None, Value::Null));
    let now = now_ms();
    json!({
        "generated_at": now,
        "host": {
            "memory_total_bytes": memory.as_ref().map(|m| m.host_total_bytes),
            "memory_available_bytes": memory.and_then(|m| m.effective_available_bytes),
            "storage_available_bytes": storage
        },
        "metrics": safe_metrics(&snapshot, now),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_scoped_numeric_aggregates_are_exposed() {
        let snapshot = json!({
            "azure_cost":{"value":12.5,"currency":"USD","observed_at":9,"token":"private"},
            "azure_resources":{"value":0,"observed_at":11},
            "exceptions":{"value":"private","observed_at":9},
            "app_insights":{"value":0,"observed_at":9},
            "unsafe":{"value":1,"observed_at":9}
        });
        let result = safe_metrics(&snapshot, 10);
        assert_eq!(
            result["azure_cost"]["value"],
            json!({"amount":12.5,"currency":"USD"})
        );
        assert_eq!(result["azure_resources"]["status"], "not_configured");
        assert_eq!(result["exceptions"]["status"], "not_configured");
        assert_eq!(result["app_insights"]["value"], 0);
        assert_eq!(result["azure_cost"]["status"], "observed");
        assert_eq!(
            safe_metrics(&snapshot, STALE_MS + 10)["azure_cost"]["status"],
            "stale"
        );
        assert!(result.get("unsafe").is_none());
        assert!(!result.to_string().contains("private"));
    }
}
