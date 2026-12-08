//! Angular-specific preparation and verification; shared scoped execution lifecycle.
use crate::{
    authority::Authority,
    service::detached::{Description, DetachedCall},
    Registry, Scope,
};
use anyhow::Result;
use serde_json::Value;
impl Registry {
    pub(crate) fn call_angular(
        &self,
        authority: &dyn Authority,
        scope: &Scope,
        name: &str,
        args: Value,
    ) -> Result<Value> {
        DetachedCall::new(
            self,
            authority,
            scope,
            name,
            args,
            Description {
                domain: "Angular",
                effect: "isolated offline Angular build and frozen host DOM checks",
                failure_reason: "detached_angular_check_not_committed",
            },
        )
        .execute(
            crate::angular_check::prepare_call,
            crate::angular_check::compute,
            crate::angular_check::finish,
        )
    }
}
