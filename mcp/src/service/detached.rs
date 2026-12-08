//! Call-scoped admission, computation and publication. Domain operations own
//! preparation, execution and final verification; authority is checked twice.
use super::failure::CallFailure;
use crate::{
    authority::Authority,
    contracts::{EmbeddedContracts, ToolContracts},
    governance, Registry, Scope, ToolContext,
};
use anyhow::{ensure, Context, Result};
use rusqlite::{Connection, TransactionBehavior};
use serde_json::{json, Value};
use std::cell::Cell;

pub(crate) struct Description {
    pub domain: &'static str,
    pub effect: &'static str,
    pub failure_reason: &'static str,
}

pub(crate) struct DetachedCall<'a> {
    registry: &'a Registry,
    authority: &'a dyn Authority,
    scope: &'a Scope,
    name: &'a str,
    arguments: Value,
    description: Description,
    publication_started: Option<&'a Cell<bool>>,
}
impl<'a> DetachedCall<'a> {
    pub fn new(
        registry: &'a Registry,
        authority: &'a dyn Authority,
        scope: &'a Scope,
        name: &'a str,
        arguments: Value,
        description: Description,
    ) -> Self {
        Self {
            registry,
            authority,
            scope,
            name,
            arguments,
            description,
            publication_started: None,
        }
    }
    /// Only for computation with no external effects. The domain must set the
    /// marker immediately before publication could first affect the workspace.
    /// Existing scratch/SDK calls conservatively retain dispatch as the boundary.
    pub fn with_publication_boundary(mut self, started: &'a Cell<bool>) -> Self {
        self.publication_started = Some(started);
        self
    }
    /// Trusted host precondition observation only. Reuse dispatch admission,
    /// but perform no computation, publication or tool-call audit. Execution
    /// must independently admit and prepare the eventual call again.
    pub fn observe_preconditions(
        &self,
        observe: impl FnOnce(&ToolContext<'_>, &Value) -> Result<Value>,
    ) -> Result<Value> {
        let mut db = self.authority.open(self.scope)?;
        let tx = db.transaction()?;
        let policy = governance::load(&tx, &self.scope.run.to_string())?
            .context("precondition observation requires current policy")?;
        self.authorize(&policy, &tx)?;
        let observed = observe(
            &ToolContext {
                authority: self.authority,
                scope: self.scope,
                policy: &policy,
                db: &tx,
            },
            &self.arguments,
        )?;
        tx.commit()?;
        Ok(observed)
    }
    pub fn execute<P, C>(
        self,
        prepare: impl FnOnce(&ToolContext<'_>, &Value) -> Result<P>,
        compute: impl FnOnce(&P) -> Result<C>,
        finish: impl FnOnce(&ToolContext<'_>, &Value, &P, C) -> Result<Value>,
    ) -> Result<Value> {
        let (registry, authority, scope, name, args, description) = (
            self.registry,
            self.authority,
            self.scope,
            self.name,
            &self.arguments,
            &self.description,
        );
        let mut db = authority.open(scope)?;
        let sha = crate::digest(&serde_json::to_vec(&args)?);
        let mut dispatched = false;
        let outcome = (|| -> Result<Value> {
            let (prepared, revision, approval) = {
                let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                let policy = governance::load(&tx, &scope.run.to_string())?
                    .with_context(|| format!("{} requires current policy", description.domain))?;
                self.authorize(&policy, &tx)?;
                let prepared = prepare(
                    &ToolContext {
                        authority,
                        scope,
                        policy: &policy,
                        db: &tx,
                    },
                    args,
                )?;
                registry.audit.record(&tx, scope.run, "mcp_tool_dispatch", &json!({"actor":scope.actor,"phase":scope.phase,"tool":name,"arguments_sha256":sha,"policy_revision":policy.revision,"status":"dispatch_reserved","native_effect":description.effect,"generation_established":false}))?;
                let approval: Option<String> = tx.query_row(
                    "SELECT approval FROM jobs WHERE run_id=?1",
                    [scope.run.to_string()],
                    |r| r.get(0),
                )?;
                tx.commit()?;
                (prepared, policy.revision, approval)
            };
            dispatched = true;
            let result = compute(&prepared)?;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let policy = governance::load(&tx, &scope.run.to_string())?.with_context(|| {
                format!("{} policy removed during execution", description.domain)
            })?;
            ensure!(
                policy.revision == revision,
                "{} policy changed during execution; no result accepted",
                description.domain
            );
            self.authorize(&policy, &tx)?;
            let current_approval: Option<String> = tx.query_row(
                "SELECT approval FROM jobs WHERE run_id=?1",
                [scope.run.to_string()],
                |r| r.get(0),
            )?;
            ensure!(
                current_approval == approval,
                "{} parent approval changed during execution",
                description.domain
            );
            let enforced = crate::contract_execution::enabled(&policy, scope);
            let result = finish(
                &ToolContext {
                    authority,
                    scope,
                    policy: &policy,
                    db: &tx,
                },
                args,
                &prepared,
                result,
            )?;
            if let Some(schema) = registry.tools[name].result_schema(Some(args)) {
                crate::contracts::validate_value(&schema, &result, "native_result")?;
            }
            crate::artifact_bindings::capture_with_repository(
                &registry.persistence,
                &tx,
                scope,
                name,
                args,
                &result,
                revision,
            )?;
            let receipt =
                super::rpc::native_receipt(scope, name, &sha, &result, revision, enforced)?;
            let envelope = json!({"value":result,"receipt":receipt});
            super::rpc::check_tool_frame(&envelope)?;
            registry
                .audit
                .record(&tx, scope.run, "mcp_tool_call", &receipt)?;
            tx.commit()?;
            Ok(envelope)
        })();
        outcome.map_err(|error| {
            // Failure bookkeeping is best-effort. Pure preparation/computation
            // can establish that publication never began; dispatched SDK work
            // keeps its existing conservative uncertain-effect classification.
            let effect_started = self
                .publication_started
                .map_or(dispatched, Cell::get);
            let failure = CallFailure::after_dispatch(effect_started);
            let _ = registry.audit.record(&db, scope.run, failure.audit_kind(), &json!({"actor":scope.actor,"phase":scope.phase,"tool":name,"arguments_sha256":sha,"status":failure.status(),"payload_logged":false,"reason":description.failure_reason}));
            if self.publication_started.is_some() && effect_started {
                super::failure::external_write(error, false, false)
            } else {
                error
            }
        })
    }
}

impl DetachedCall<'_> {
    fn authorize(&self, policy: &governance::Policy, db: &Connection) -> Result<()> {
        let (registry, authority, scope, name, args, domain) = (
            self.registry,
            self.authority,
            self.scope,
            self.name,
            &self.arguments,
            self.description.domain,
        );
        EmbeddedContracts.validate(name, args)?;
        ensure!(
            scope.expected_revision.is_none_or(|r| r == policy.revision),
            "{domain} source policy epoch changed"
        );
        let tool = registry
            .tools
            .get(name)
            .with_context(|| format!("{domain} native tool not registered"))?;
        ensure!(
            tool.phases().contains(&scope.phase),
            "{domain} tool phase unavailable"
        );
        policy.authorize(&scope.actor, name, args)?;
        crate::contract_execution::check(registry, authority, db, scope, policy, name, args)?;
        let state: String = db.query_row(
            "SELECT state FROM jobs WHERE run_id=?1",
            [scope.run.to_string()],
            |r| r.get(0),
        )?;
        ensure!(
            matches!(state.as_str(), "approved" | "running"),
            "{domain} requires an approved active job"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        service::audit::{AuditSink, SqliteAudit},
        test_support::Fixture,
    };
    use std::{cell::Cell, sync::Arc};
    use uuid::Uuid;

    struct CompletionFailure;
    impl AuditSink for CompletionFailure {
        fn record(&self, db: &Connection, run: Uuid, kind: &str, body: &Value) -> Result<()> {
            if kind == "mcp_tool_call" {
                anyhow::bail!("fixture audit failure");
            }
            SqliteAudit.record(db, run, kind, body)
        }
    }

    #[test]
    fn pure_computation_rechecks_authority_before_its_publication_boundary() {
        for mode in ["compute", "policy", "approval", "cancel", "publication"] {
            let f = Fixture::new();
            let db = f.db();
            let registry = Registry::new();
            let published = Cell::new(false);
            let result = DetachedCall::new(
                &registry,
                &f.authority,
                &f.scope,
                "integer_arithmetic",
                json!({"calculations":[{"id":"one","values":[1],"subtract":0}]}),
                Description {
                    domain: "FIXTURE",
                    effect: "pure fixture computation before publication marker",
                    failure_reason: "fixture_not_committed",
                },
            )
            .with_publication_boundary(&published)
            .execute(
                |_, _| Ok(()),
                |_| {
                    // This independent writer also proves computation does not
                    // retain admission's database writer lock.
                    let db = f.db();
                    match mode {
                        "compute" => anyhow::bail!("fixture compute failure"),
                        "policy" => {
                            let mut policy =
                                governance::load(&db, &f.scope.run.to_string())?.unwrap();
                            let prior = policy.revision;
                            policy.revision += 1;
                            governance::save(&db, &f.scope.run.to_string(), &policy, prior)?;
                        }
                        "approval" => {
                            db.execute("UPDATE jobs SET approval='null'", [])?;
                        }
                        "cancel" => {
                            db.execute("UPDATE jobs SET state='cancelled'", [])?;
                        }
                        _ => {}
                    }
                    Ok(())
                },
                |_, _, _, _| {
                    published.set(true);
                    anyhow::bail!("fixture publication failure")
                },
            );
            let error = result.unwrap_err();
            assert_eq!(published.get(), mode == "publication", "{mode}");
            assert_eq!(
                error.to_string().contains("External write"),
                mode == "publication",
                "{mode}: {error:?}"
            );
            let kinds: Vec<String> = db
                .prepare("SELECT kind FROM audit WHERE kind LIKE 'mcp_tool_%' ORDER BY seq")
                .unwrap()
                .query_map([], |row| row.get(0))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap();
            assert_eq!(
                kinds,
                [
                    "mcp_tool_dispatch",
                    if mode == "publication" {
                        "mcp_tool_effect_uncertain"
                    } else {
                        "mcp_tool_rejected"
                    },
                ],
                "{mode}"
            );
        }
    }

    #[test]
    fn detached_lifecycle_rechecks_authority_releases_writer_lock_and_commits_atomically() {
        for mode in [
            "success",
            "policy",
            "approval",
            "audit",
            "compute_error",
            "denied",
        ] {
            let f = Fixture::new();
            let db = f.db();
            db.execute_batch("CREATE TABLE fixture_results(value TEXT)")
                .unwrap();
            if mode == "denied" {
                db.execute("UPDATE jobs SET state='cancelled'", []).unwrap();
            }
            let registry = if mode == "audit" {
                Registry::with_audit(Arc::new(CompletionFailure))
            } else {
                Registry::new()
            };
            let prepared = Cell::new(false);
            let computed = Cell::new(false);
            let finished = Cell::new(false);
            let result=DetachedCall::new(&registry,&f.authority,&f.scope,"integer_arithmetic",json!({"calculations":[{"id":"one","values":[1],"subtract":0}]}),Description{domain:"FIXTURE",effect:"simulated SDK computation only",failure_reason:"fixture_not_committed"}).execute(
                |_,_| {prepared.set(true);Ok(())},
                |_| {
                    computed.set(true);
                    // A separate writer can commit here: no SDK execution may
                    // hold the initial admission transaction open.
                    let db=f.db();db.execute_batch("CREATE TABLE independent_writer(value TEXT)")?;
                    if mode=="policy" {
                        let mut policy=governance::load(&db,&f.scope.run.to_string())?.unwrap();
                        let prior=policy.revision;policy.revision+=1;governance::save(&db,&f.scope.run.to_string(),&policy,prior)?;
                    }
                    if mode=="approval" {db.execute("UPDATE jobs SET approval=?1",[json!({"owner":f.scope.owner,"sha256":"frozen","type":"local_operator_approval","updated":true}).to_string()])?;}
                    if mode=="compute_error" {anyhow::bail!("fixture compute failure");}
                    Ok(())
                },
                |context,_,_,_| {
                    finished.set(true);context.db.execute("INSERT INTO fixture_results VALUES('observation')",[])?;
                    Ok(json!({"calculations":[{"id":"one","sum":1,"difference":1}],"exact":true}))
                }
            );
            assert_eq!(result.is_ok(), mode == "success", "{mode}: {result:?}");
            assert_eq!(prepared.get(), mode != "denied");
            assert_eq!(computed.get(), mode != "denied");
            assert_eq!(finished.get(), matches!(mode, "success" | "audit"));
            let count: i64 = db
                .query_row("SELECT COUNT(*) FROM fixture_results", [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, i64::from(mode == "success"), "{mode}");
            let kinds: Vec<String> = db
                .prepare("SELECT kind FROM audit WHERE kind LIKE 'mcp_tool_%' ORDER BY seq")
                .unwrap()
                .query_map([], |r| r.get(0))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap();
            assert_eq!(
                kinds,
                if mode == "success" {
                    vec!["mcp_tool_dispatch", "mcp_tool_call"]
                } else if mode == "denied" {
                    vec!["mcp_tool_rejected"]
                } else {
                    vec!["mcp_tool_dispatch", "mcp_tool_effect_uncertain"]
                },
                "{mode}"
            );
        }
    }
}
