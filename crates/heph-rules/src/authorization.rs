use crate::decision::deny;
use crate::{
    ActionKind, AuditObligation, EffectPermission, ExternalPolicyDecision, FailureCode,
    IdentityKind, ResourceKind, RuleDecision, RuleEffect, RuleInput,
};

pub fn decide_action(input: RuleInput) -> RuleDecision {
    if !supported_action_shape(input) {
        return deny(FailureCode::InvalidArgument);
    }
    if !input.has_active_binding {
        return deny(FailureCode::UnboundAgent);
    }
    if input.external_policy_decision != ExternalPolicyDecision::Allow {
        return deny(FailureCode::PolicyDenied);
    }

    RuleDecision {
        effect: RuleEffect::Allow,
        effect_permission: EffectPermission::Allowed,
        audit_obligation: AuditObligation::Required,
        failure_code: None,
    }
}

fn supported_action_shape(input: RuleInput) -> bool {
    input.actor_kind == IdentityKind::Agent
        && input.action_kind == ActionKind::GitCommitFiles
        && input.resource_kind == ResourceKind::Repository
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_supported_bound_cedar_allow() {
        let decision = decide_action(RuleInput {
            actor_kind: IdentityKind::Agent,
            action_kind: ActionKind::GitCommitFiles,
            resource_kind: ResourceKind::Repository,
            has_active_binding: true,
            external_policy_decision: ExternalPolicyDecision::Allow,
        });

        assert_eq!(decision.effect, RuleEffect::Allow);
        assert_eq!(decision.effect_permission, EffectPermission::Allowed);
        assert_eq!(decision.audit_obligation, AuditObligation::Required);
        assert_eq!(decision.failure_code, None);
    }

    #[test]
    fn denies_unbound_agent() {
        let decision = decide_action(RuleInput {
            actor_kind: IdentityKind::Agent,
            action_kind: ActionKind::GitCommitFiles,
            resource_kind: ResourceKind::Repository,
            has_active_binding: false,
            external_policy_decision: ExternalPolicyDecision::Allow,
        });

        assert_eq!(decision.effect, RuleEffect::Deny);
        assert_eq!(decision.effect_permission, EffectPermission::Forbidden);
        assert_eq!(decision.failure_code, Some(FailureCode::UnboundAgent));
    }

    #[test]
    fn denies_cedar_deny() {
        let decision = decide_action(RuleInput {
            actor_kind: IdentityKind::Agent,
            action_kind: ActionKind::GitCommitFiles,
            resource_kind: ResourceKind::Repository,
            has_active_binding: true,
            external_policy_decision: ExternalPolicyDecision::Deny,
        });

        assert_eq!(decision.effect, RuleEffect::Deny);
        assert_eq!(decision.effect_permission, EffectPermission::Forbidden);
        assert_eq!(decision.failure_code, Some(FailureCode::PolicyDenied));
    }
}
