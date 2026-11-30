//! Public browsing retains the shared detached admission/revalidation boundary.
use crate::{
    authority::Authority,
    service::detached::{Description, DetachedCall},
    Registry, Scope,
};
use anyhow::Result;
use serde_json::Value;
impl Registry {
    pub(crate) fn call_public_capture(
        &self,
        authority: &dyn Authority,
        scope: &Scope,
        name: &str,
        args: Value,
    ) -> Result<Value> {
        DetachedCall::new(self,authority,scope,name,args,Description{
            domain:"public source",effect:"anonymous public browsing in a network-denied browser, followed by new confined source-artifact publication",
            failure_reason:"public_capture_not_committed",
        }).execute(crate::public_capture::prepare,crate::public_capture::compute,
            |context,args,prepared,result|crate::public_capture::finish(&self.persistence,context,args,prepared,result))
    }
}
