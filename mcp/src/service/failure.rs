//! Shared failure semantics. Observation is not proof that an external effect
//! was absent. Domain admission errors retain their original causes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallFailure {
    Rejected,
    EffectUncertain,
}
impl CallFailure {
    pub fn after_dispatch(dispatched: bool) -> Self {
        if dispatched {
            Self::EffectUncertain
        } else {
            Self::Rejected
        }
    }
    pub fn status(self) -> &'static str {
        match self {
            Self::Rejected => "rejected",
            Self::EffectUncertain => "effect_uncertain",
        }
    }
    pub fn audit_kind(self) -> &'static str {
        match self {
            Self::Rejected => "mcp_tool_rejected",
            Self::EffectUncertain => "mcp_tool_effect_uncertain",
        }
    }
}

pub fn external_write(error: anyhow::Error, rename: bool, audit_failed: bool) -> anyhow::Error {
    let message = match (rename, audit_failed) {
        (true, true) => "External rename completed but its audit receipt failed; inspect BOTH source and destination workspace paths and hashes before retrying",
        (false, true) => "External write completed but its audit receipt failed; inspect the workspace path and hash before retrying",
        (true, false) => "External rename was not proven absent; inspect BOTH source and destination workspace paths and hashes before retrying",
        (false, false) => "External write was not proven absent; inspect the workspace path and hash before retrying",
    };
    error.context(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uncertainty_and_context_never_erase_the_original_error() {
        assert_eq!(
            CallFailure::after_dispatch(false).audit_kind(),
            "mcp_tool_rejected"
        );
        assert_eq!(
            CallFailure::after_dispatch(true).status(),
            "effect_uncertain"
        );
        let error = external_write(anyhow::anyhow!("original storage cause"), true, true);
        assert!(error.to_string().contains("BOTH"));
        assert_eq!(error.root_cause().to_string(), "original storage cause");
    }
}
