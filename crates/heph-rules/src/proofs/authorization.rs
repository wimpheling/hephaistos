use crate::*;

#[kani::proof]
fn unbound_agent_is_always_denied() {
    let cedar_allows: bool = kani::any();
    let input = RuleInput {
        actor_kind: IdentityKind::Agent,
        action_kind: ActionKind::GitCommitFiles,
        resource_kind: ResourceKind::Repository,
        has_active_binding: false,
        external_policy_decision: policy_decision(cedar_allows),
    };

    let decision = decide_action(input);

    assert_eq!(decision.effect, RuleEffect::Deny);
    assert_eq!(decision.effect_permission, EffectPermission::Forbidden);
    assert_eq!(decision.audit_obligation, AuditObligation::Required);
    assert_eq!(decision.failure_code, Some(FailureCode::UnboundAgent));
}

#[kani::proof]
fn cedar_deny_never_allows_effect() {
    let has_active_binding: bool = kani::any();
    let input = RuleInput {
        actor_kind: IdentityKind::Agent,
        action_kind: ActionKind::GitCommitFiles,
        resource_kind: ResourceKind::Repository,
        has_active_binding,
        external_policy_decision: ExternalPolicyDecision::Deny,
    };

    let decision = decide_action(input);

    assert_eq!(decision.effect, RuleEffect::Deny);
    assert_eq!(decision.effect_permission, EffectPermission::Forbidden);
    assert!(decision.failure_code.is_some());
}

#[kani::proof]
fn effect_requires_binding_and_cedar_allow() {
    let has_active_binding: bool = kani::any();
    let cedar_allows: bool = kani::any();
    let input = RuleInput {
        actor_kind: IdentityKind::Agent,
        action_kind: ActionKind::GitCommitFiles,
        resource_kind: ResourceKind::Repository,
        has_active_binding,
        external_policy_decision: policy_decision(cedar_allows),
    };

    let decision = decide_action(input);

    if decision.effect_permission == EffectPermission::Allowed {
        assert!(has_active_binding);
        assert!(cedar_allows);
        assert_eq!(decision.effect, RuleEffect::Allow);
        assert_eq!(decision.failure_code, None);
    }
}

#[kani::proof]
fn every_decision_requires_audit() {
    let input = RuleInput {
        actor_kind: any_identity_kind(),
        action_kind: any_action_kind(),
        resource_kind: any_resource_kind(),
        has_active_binding: kani::any(),
        external_policy_decision: any_external_policy_decision(),
    };

    let decision = decide_action(input);

    assert_eq!(decision.audit_obligation, AuditObligation::Required);
}

#[kani::proof]
fn unsupported_action_is_denied() {
    let input = RuleInput {
        actor_kind: IdentityKind::Agent,
        action_kind: ActionKind::Unknown,
        resource_kind: ResourceKind::Repository,
        has_active_binding: kani::any(),
        external_policy_decision: policy_decision(kani::any()),
    };

    let decision = decide_action(input);

    assert_eq!(decision.effect, RuleEffect::Deny);
    assert_eq!(decision.effect_permission, EffectPermission::Forbidden);
    assert_eq!(decision.failure_code, Some(FailureCode::InvalidArgument));
}

fn policy_decision(allow: bool) -> ExternalPolicyDecision {
    if allow {
        ExternalPolicyDecision::Allow
    } else {
        ExternalPolicyDecision::Deny
    }
}

fn any_identity_kind() -> IdentityKind {
    let n: usize = kani::any();
    kani::assume(n < IdentityKind::ALL.len());
    IdentityKind::ALL[n]
}

fn any_action_kind() -> ActionKind {
    let n: usize = kani::any();
    kani::assume(n < ActionKind::ALL.len());
    ActionKind::ALL[n]
}

fn any_resource_kind() -> ResourceKind {
    let n: usize = kani::any();
    kani::assume(n < ResourceKind::ALL.len());
    ResourceKind::ALL[n]
}

fn any_external_policy_decision() -> ExternalPolicyDecision {
    let n: usize = kani::any();
    kani::assume(n < ExternalPolicyDecision::ALL.len());
    ExternalPolicyDecision::ALL[n]
}
