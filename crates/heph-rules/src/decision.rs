use crate::{AuditObligation, EffectPermission, FailureCode, RuleDecision, RuleEffect};

pub(crate) fn deny(failure_code: FailureCode) -> RuleDecision {
    RuleDecision {
        effect: RuleEffect::Deny,
        effect_permission: EffectPermission::Forbidden,
        audit_obligation: AuditObligation::Required,
        failure_code: Some(failure_code),
    }
}

pub(crate) fn allow() -> RuleDecision {
    RuleDecision {
        effect: RuleEffect::Allow,
        effect_permission: EffectPermission::Allowed,
        audit_obligation: AuditObligation::Required,
        failure_code: None,
    }
}
