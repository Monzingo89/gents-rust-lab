//! Bounded discovery of one current actor capability; never execution authority.
use crate::{
    contracts::{EmbeddedContracts, ToolContracts},
    skills, Phase, Tool, ToolContext,
};
use anyhow::{Context, Result};
use serde_json::Value;

pub struct Describe;
impl Tool for Describe {
    fn name(&self) -> &'static str {
        "tool_describe"
    }
    fn source(&self) -> &'static str {
        file!()
    }
    fn schema(&self) -> Value {
        EmbeddedContracts.input_schema(self.name()).unwrap()
    }
    fn description(&self) -> &'static str {
        "Read one complete compiled tool contract/input schema available to the current actor and phase. Requires tool_describe and a current grant for the requested tool. Metadata grants no execution, skill, file, model or budget authority. No network or workspace writes."
    }
    fn read_only(&self) -> bool {
        true
    }
    fn execute(&self, context: &ToolContext<'_>, arguments: Value) -> Result<Value> {
        EmbeddedContracts.validate(self.name(), &arguments)?;
        let phase = match context.scope.phase {
            Phase::Planner => "planner",
            Phase::Worker => "worker",
        };
        let name = arguments["name"]
            .as_str()
            .context("capability name required")?;
        let mut capabilities = vec![skills::describe_capability(phase, name)?];
        context
            .policy
            .filter(&context.scope.actor, false, &mut capabilities);
        capabilities
            .pop()
            .context("requested capability is not currently granted to this actor")
    }
}
