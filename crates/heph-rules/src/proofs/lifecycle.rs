use crate::*;

#[kani::proof]
fn active_runtime_blocks_agent_start() {
    let active_runtime_exists: bool = kani::any();
    let decision = decide_agent_start(AgentStartInput {
        instance_is_active: true,
        revision_is_available: true,
        requirements_satisfied: true,
        active_runtime_exists,
    });

    if active_runtime_exists {
        assert_eq!(decision.effect, RuleEffect::Deny);
        assert_eq!(decision.effect_permission, EffectPermission::Forbidden);
        assert_eq!(
            decision.failure_code,
            Some(FailureCode::ConcurrentVMExecution)
        );
    } else {
        assert_eq!(decision.effect, RuleEffect::Allow);
        assert_eq!(decision.effect_permission, EffectPermission::Allowed);
        assert_eq!(decision.failure_code, None);
    }
    assert_eq!(decision.audit_obligation, AuditObligation::Required);
}

#[kani::proof]
fn instance_creation_requires_immutable_revision() {
    let input = InstanceCreateInput {
        revision_exists: kani::any(),
        revision_is_immutable: kani::any(),
        config_is_valid: kani::any(),
    };
    let decision = decide_instance_create(input);

    if decision.effect == RuleEffect::Allow {
        assert!(input.revision_exists);
        assert!(input.revision_is_immutable);
        assert!(input.config_is_valid);
    }
    assert_eq!(decision.audit_obligation, AuditObligation::Required);
}

#[kani::proof]
fn resource_attachment_requires_scope_and_capability() {
    let input = ResourceAttachInput {
        instance_is_active: kani::any(),
        same_project: kani::any(),
        provider_is_ready: kani::any(),
        surface_is_declared: kani::any(),
        surface_is_unattached: kani::any(),
        capabilities_allowed: kani::any(),
    };
    let decision = decide_resource_attach(input);

    if decision.effect == RuleEffect::Allow {
        assert!(input.instance_is_active);
        assert!(input.same_project);
        assert!(input.provider_is_ready);
        assert!(input.surface_is_declared);
        assert!(input.surface_is_unattached);
        assert!(input.capabilities_allowed);
    }
    assert_eq!(decision.audit_obligation, AuditObligation::Required);
}

#[kani::proof]
fn agent_start_requires_revision_resources_and_idle_runtime() {
    let input = AgentStartInput {
        instance_is_active: kani::any(),
        revision_is_available: kani::any(),
        requirements_satisfied: kani::any(),
        active_runtime_exists: kani::any(),
    };
    let decision = decide_agent_start(input);

    if decision.effect == RuleEffect::Allow {
        assert!(input.instance_is_active);
        assert!(input.revision_is_available);
        assert!(input.requirements_satisfied);
        assert!(!input.active_runtime_exists);
    }
    assert_eq!(decision.audit_obligation, AuditObligation::Required);
}

#[kani::proof]
fn instance_upgrade_requires_same_definition_and_idle_runtime() {
    let input = InstanceUpgradeInput {
        instance_is_active: kani::any(),
        target_revision_exists: kani::any(),
        same_definition: kani::any(),
        active_runtime_exists: kani::any(),
    };
    let decision = decide_instance_upgrade(input);

    if decision.effect == RuleEffect::Allow {
        assert!(input.instance_is_active);
        assert!(input.target_revision_exists);
        assert!(input.same_definition);
        assert!(!input.active_runtime_exists);
    }
    assert_eq!(decision.audit_obligation, AuditObligation::Required);
}

#[kani::proof]
fn instance_delete_plan_covers_runtime_and_attachments() {
    let input = InstanceDeleteInput {
        instance_is_active: kani::any(),
        active_runtime_exists: kani::any(),
        active_attachments_exist: kani::any(),
    };
    let decision = plan_instance_delete(input);

    if decision.effect == RuleEffect::Allow {
        assert!(input.instance_is_active);
        assert_eq!(decision.stop_runtime_required, input.active_runtime_exists);
        assert_eq!(
            decision.detach_resources_required,
            input.active_attachments_exist
        );
    }
    assert_eq!(decision.audit_obligation, AuditObligation::Required);
}

#[kani::proof]
fn deletion_cannot_finalize_with_live_dependencies() {
    let active_runtime_exists: bool = kani::any();
    let active_attachments_exist: bool = kani::any();
    let decision = decide_delete_finalize(active_runtime_exists, active_attachments_exist);

    if decision.effect == RuleEffect::Allow {
        assert!(!active_runtime_exists);
        assert!(!active_attachments_exist);
    }
    assert_eq!(decision.audit_obligation, AuditObligation::Required);
}

#[kani::proof]
fn resource_deletion_requires_no_active_attachments() {
    let input = ResourceDeleteInput {
        resource_is_active: kani::any(),
        active_attachments_exist: kani::any(),
    };
    let decision = decide_resource_delete(input);

    if decision.effect == RuleEffect::Allow {
        assert!(input.resource_is_active);
        assert!(!input.active_attachments_exist);
    }
    assert_eq!(decision.audit_obligation, AuditObligation::Required);
}

#[kani::proof]
fn runtime_activation_preserves_instance_revision_pin() {
    let input = RuntimeActivationInput {
        runtime_revision_matches_instance: kani::any(),
    };
    let decision = decide_runtime_activation(input);

    if decision.effect == RuleEffect::Allow {
        assert!(input.runtime_revision_matches_instance);
    }
    assert_eq!(decision.audit_obligation, AuditObligation::Required);
}
