//! Shared non-qualification guarantees in SDK diagnostic output schemas.
//! Status enums and actual acceptance rules remain with each verifier.
use serde_json::{json, Value};

pub fn diagnostic_schema(mut schema: Value) -> Value {
    for field in ["qualified", "promoted", "authority_granted"] {
        schema["properties"][field]["const"] = json!(false);
    }
    for field in ["model_calls", "provider_cost_usd"] {
        schema["properties"][field]["const"] = json!(0);
    }
    schema
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostics_never_turn_build_success_into_qualification() {
        let schema = diagnostic_schema(
            json!({"type":"object","properties":{"status":{"enum":["build_passed","build_failed"]},"qualified":{"type":"boolean"}}}),
        );
        assert_eq!(
            schema["properties"]["status"]["enum"],
            json!(["build_passed", "build_failed"])
        );
        assert_eq!(schema["properties"]["qualified"]["const"], false);
        assert_eq!(schema["properties"]["authority_granted"]["const"], false);
        assert_eq!(schema["properties"]["model_calls"]["const"], 0);
    }
}
