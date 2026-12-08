//! .NET-specific preparation and verification; shared scoped execution lifecycle.
use crate::{
    authority::Authority,
    service::detached::{Description, DetachedCall},
    Registry, Scope,
};
use anyhow::Result;
use serde_json::Value;
impl Registry {
    pub(crate) fn call_dotnet(
        &self,
        authority: &dyn Authority,
        scope: &Scope,
        name: &str,
        args: Value,
    ) -> Result<Value> {
        let mode = crate::dotnet_check::Mode::from_tool(name)?;
        DetachedCall::new(
            self,
            authority,
            scope,
            name,
            args,
            Description {
                domain: ".NET",
                effect: if name == "dotnet_api_check" {
                    "isolated compile and frozen host loopback HTTP checks"
                } else {
                    "isolated offline scratch compilation only"
                },
                failure_reason: "detached_compile_not_committed",
            },
        )
        .execute(
            |context, args| crate::dotnet_check::prepare_call_mode(context, args, mode),
            crate::dotnet_check::compute,
            crate::dotnet_check::finish,
        )
    }
}
