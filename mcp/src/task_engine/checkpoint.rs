//! Host-owned continuation of read-only workflow computation, never acceptance.
use super::{contracts::*, resources::*, workflows::NodeReceipt};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Mutex};

pub const MAX_BYTES: usize = 1_048_576;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Checkpoint {
    pub version: u32,
    pub binding: String,
    pub request: TaskRequest,
    pub plan: ExecutionPlan,
    pub evidence: Vec<Evidence>,
    pub consumption: Consumption,
    pub receipts: BTreeMap<String, NodeReceipt>,
    pub attempts: BTreeMap<String, u32>,
    pub deadlines: BTreeMap<String, u64>,
}
impl Checkpoint {
    pub fn validate(&self) -> Result<()> {
        self.request.validate()?;
        ensure!(
            self.version == 1
                && self.binding.len() == 64
                && self.binding.bytes().all(|b| b.is_ascii_hexdigit())
                && self.plan.task_id == self.request.task_id
                && (1..=64).contains(&self.plan.nodes.len())
                && self.plan.original_objective_sha256
                    == crate::digest(self.request.original_ask.as_bytes())
                && self.receipts.len() <= self.plan.nodes.len()
                && self.attempts.len() <= self.plan.nodes.len()
                && self.deadlines.len() <= self.plan.nodes.len()
                && self.evidence.len() <= 8,
            "invalid workflow continuation identity or bounds"
        );
        for (id, attempts) in &self.attempts {
            ensure!(
                self.plan.nodes.iter().any(|node| &node.id == id)
                    && *attempts > 0
                    && self.deadlines.contains_key(id)
                    && *attempts <= self.consumption.reserved_calls,
                "invalid persisted node reservation"
            );
        }
        ensure!(
            self.deadlines
                .iter()
                .all(|(id, deadline)| *deadline > 0
                    && self.plan.nodes.iter().any(|node| &node.id == id)),
            "invalid persisted node deadline"
        );
        ensure!(
            self.attempts
                .values()
                .try_fold(0u32, |sum, n| sum.checked_add(*n))
                .is_some_and(|sum| sum <= self.consumption.reserved_calls),
            "node reservations exceed global debit"
        );
        for (id, receipt) in &self.receipts {
            let node = self
                .plan
                .nodes
                .iter()
                .find(|node| &node.id == id)
                .context("checkpoint node is not in its plan")?;
            ensure!(
                id == &receipt.node
                    && node.provider_model.as_ref() == Some(&receipt.model)
                    && node
                        .dependencies
                        .iter()
                        .all(|source| self.receipts.contains_key(source))
                    && self.attempts.get(id) == Some(&receipt.attempts)
                    && receipt.output.status != "tool",
                "invalid persisted node receipt"
            );
        }
        ensure!(
            serde_json::to_vec(self)?.len() <= MAX_BYTES,
            "workflow continuation exceeds byte bound"
        );
        Ok(())
    }
}

/// Implemented by the trusted host, not by model-generated tool arguments.
/// A save must durably complete or fail before the next operation starts.
pub trait Store: Send + Sync {
    fn load(&self) -> Result<Option<Checkpoint>>;
    fn save(&self, checkpoint: &Checkpoint) -> Result<()>;
}

pub(crate) struct Journal<'a> {
    state: Mutex<Checkpoint>,
    store: Option<&'a dyn Store>,
}
impl<'a> Journal<'a> {
    pub fn new(
        store: Option<&'a dyn Store>,
        binding: String,
        request: &TaskRequest,
        plan: &ExecutionPlan,
        evidence: &[Evidence],
        budget: &Budget,
    ) -> Result<Self> {
        let previous = store.map(Store::load).transpose()?.flatten();
        if let Some(previous) = &previous {
            previous.validate()?;
            ensure!(
                previous.plan.plan_id != plan.plan_id || previous.binding == binding,
                "workflow continuation inputs or policy changed; no replay"
            );
        }
        let state = match previous {
            Some(state) if state.binding == binding => {
                budget.restore(&state.consumption)?;
                state
            }
            _ => Checkpoint {
                version: 1,
                binding,
                request: request.clone(),
                plan: plan.clone(),
                evidence: evidence.to_vec(),
                consumption: budget.consumption()?,
                receipts: BTreeMap::new(),
                attempts: BTreeMap::new(),
                deadlines: BTreeMap::new(),
            },
        };
        Ok(Self {
            state: Mutex::new(state),
            store,
        })
    }
    pub fn receipts(&self) -> Result<BTreeMap<String, NodeReceipt>> {
        Ok(self
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("checkpoint unavailable"))?
            .receipts
            .clone())
    }
    pub fn attempts(&self, node: &str) -> Result<u32> {
        Ok(*self
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("checkpoint unavailable"))?
            .attempts
            .get(node)
            .unwrap_or(&0))
    }
    pub fn deadline(&self, node: &str, proposed: u64) -> Result<u64> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("checkpoint unavailable"))?;
        Ok(*state.deadlines.entry(node.into()).or_insert(proposed))
    }
    pub fn reserve(&self, node: &str, budget: &Budget, model_call: bool) -> Result<()> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("checkpoint unavailable"))?;
        if model_call {
            let used = state.attempts.entry(node.into()).or_default();
            *used = used.checked_add(1).context("node reservation overflow")?;
        }
        state.consumption = budget.consumption()?;
        self.persist(&state)
    }
    pub fn complete(&self, receipt: &NodeReceipt, budget: &Budget) -> Result<()> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("checkpoint unavailable"))?;
        state.receipts.insert(receipt.node.clone(), receipt.clone());
        state.consumption = budget.consumption()?;
        self.persist(&state)
    }
    fn persist(&self, state: &Checkpoint) -> Result<()> {
        if let Some(store) = self.store {
            state.validate()?;
            store.save(state)?;
        }
        Ok(())
    }
}
