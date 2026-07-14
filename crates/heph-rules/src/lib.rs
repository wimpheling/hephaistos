macro_rules! enum_with_all {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $($variant:ident),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];
        }
    };
}

enum_with_all! {
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityKind {
    User,
    Agent,
    Service,
    Transport,
    Unknown,
}
}

enum_with_all! {
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    GitCommitFiles,
    ProjectCreate,
    RepoRegister,
    AgentRegister,
    BindingCreate,
    PolicyAttach,
    Unknown,
}
}

enum_with_all! {
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    Project,
    Repository,
    Branch,
    Runtime,
    Asset,
    SecretRef,
    Unknown,
}
}

enum_with_all! {
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalPolicyDecision {
    Allow,
    Deny,
}
}

enum_with_all! {
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleEffect {
    Allow,
    Deny,
}
}

enum_with_all! {
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectPermission {
    Allowed,
    Forbidden,
}
}

enum_with_all! {
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditObligation {
    Required,
    NotRequired,
}
}

enum_with_all! {
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureCode {
    PolicyDenied,
    UnboundAgent,
    InvalidArgument,
}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleInput {
    pub actor_kind: IdentityKind,
    pub action_kind: ActionKind,
    pub resource_kind: ResourceKind,
    pub has_active_binding: bool,
    pub external_policy_decision: ExternalPolicyDecision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleDecision {
    pub effect: RuleEffect,
    pub effect_permission: EffectPermission,
    pub audit_obligation: AuditObligation,
    pub failure_code: Option<FailureCode>,
}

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

fn deny(failure_code: FailureCode) -> RuleDecision {
    RuleDecision {
        effect: RuleEffect::Deny,
        effect_permission: EffectPermission::Forbidden,
        audit_obligation: AuditObligation::Required,
        failure_code: Some(failure_code),
    }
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

// Kani proof harnesses compile only under `cargo kani`; rust-analyzer will mark
// this module inactive during normal editing.
#[cfg(kani)]
mod proofs {
    use super::*;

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
}
