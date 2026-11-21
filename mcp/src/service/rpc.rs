//! Shared MCP response encoding and error conversion. Framing/session state and
//! admission stay with transports/Registry; this service performs no I/O.
use anyhow::{ensure, Result};
use serde_json::{json, Value};
pub const MAX_FRAME_BYTES: usize = 65536;

pub fn native_receipt(
    scope: &crate::Scope,
    name: &str,
    arguments_sha256: &str,
    result: &Value,
    revision: u64,
    enforced: bool,
) -> Result<Value> {
    let mut receipt = json!({"actor":scope.actor,"phase":scope.phase,"tool":name,"arguments_sha256":arguments_sha256,"result_sha256":crate::digest(&serde_json::to_vec(result)?),"policy_revision":revision,"provider_cost_usd":0,"status":"completed"});
    if enforced {
        receipt["contract_enforced"] = json!(true);
    }
    Ok(receipt)
}

pub fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
pub fn tool_response(result: Result<Value>) -> Value {
    match result {
        Ok(value) => {
            json!({"content":[{"type":"text","text":value.to_string()}],"structuredContent":value,"isError":false})
        }
        Err(error) => {
            json!({"content":[{"type":"text","text":format!("Local tool rejected: {error}")}],"isError":true})
        }
    }
}
pub fn encode_response(response: &Value, maximum: usize) -> Result<Vec<u8>> {
    let bytes = serde_json::to_vec(response)?;
    if bytes.len() <= maximum {
        return Ok(bytes);
    }
    let error = serde_json::to_vec(&error(
        response["id"].clone(),
        -32603,
        "Tool output exceeds bounded frame",
    ))?;
    ensure!(
        error.len() <= maximum,
        "MCP error response exceeds bounded frame"
    );
    Ok(error)
}
/// A result must fit before its canonical audit record can commit. Reserve the
/// full escaped maximum request ID, as both detached SDK adapters did before.
pub fn check_tool_frame(envelope: &Value) -> Result<()> {
    let frame = json!({"jsonrpc":"2.0","id":"\u{0000}".repeat(200),"result":tool_response(Ok(envelope.clone()))});
    ensure!(
        serde_json::to_vec(&frame)?.len() <= 64000,
        "Native SDK response exceeds the bounded MCP frame; no canonical result committed"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utf8_escaped_ids_and_oversize_errors_keep_rpc_contracts() {
        let value = json!({"value":"雪","receipt":{"status":"completed"}});
        let reply = tool_response(Ok(value.clone()));
        assert_eq!(reply["structuredContent"], value);
        assert_eq!(
            serde_json::from_str::<Value>(reply["content"][0]["text"].as_str().unwrap()).unwrap(),
            value
        );
        let response = json!({"jsonrpc":"2.0","id":"\u{0000}","result":"雪".repeat(30000)});
        let bounded: Value =
            serde_json::from_slice(&encode_response(&response, 65535).unwrap()).unwrap();
        assert_eq!(bounded["id"], response["id"]);
        assert_eq!(bounded["error"]["code"], -32603);
        assert!(encode_response(&response, 1).is_err());
        assert!(check_tool_frame(&value).is_ok());
        assert!(check_tool_frame(&json!({"value":"x".repeat(40000)})).is_err());
        assert_eq!(
            tool_response(Err(anyhow::anyhow!("denied")))["content"][0]["text"],
            "Local tool rejected: denied"
        );
    }
}
