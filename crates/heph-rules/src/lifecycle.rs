use crate::decision::{allow, deny};
use crate::{
    AgentStartInput, AuditObligation, DeletePlanDecision, FailureCode, InstanceCreateInput,
    InstanceDeleteInput, InstanceUpgradeInput, ResourceAttachInput, ResourceDeleteInput,
    RuleDecision, RuleEffect, RuntimeActivationInput,
};

pub fn decide_instance_create(input: InstanceCreateInput) -> RuleDecision {
    if !input.revision_exists {
        return deny(FailureCode::RevisionNotFound);
    }
    if !input.revision_is_immutable {
        return deny(FailureCode::RevisionNotImmutable);
    }
    if !input.config_is_valid {
        return deny(FailureCode::InvalidArgument);
    }
    allow()
}

pub fn decide_resource_attach(input: ResourceAttachInput) -> RuleDecision {
    if !input.instance_is_active || !input.provider_is_ready {
        return deny(FailureCode::InstanceNotActive);
    }
    if !input.same_project {
        return deny(FailureCode::ResourceScopeMismatch);
    }
    if !input.surface_is_declared || !input.surface_is_unattached || !input.capabilities_allowed {
        return deny(FailureCode::CapabilityDenied);
    }
    allow()
}

pub fn decide_runtime_activation(input: RuntimeActivationInput) -> RuleDecision {
    if !input.runtime_revision_matches_instance {
        return deny(FailureCode::RevisionMismatch);
    }
    allow()
}

pub fn decide_agent_start(input: AgentStartInput) -> RuleDecision {
    if !input.instance_is_active {
        return deny(FailureCode::InstanceNotActive);
    }
    if !input.revision_is_available {
        return deny(FailureCode::RevisionNotFound);
    }
    if !input.requirements_satisfied {
        return deny(FailureCode::MissingRequiredResources);
    }
    if input.active_runtime_exists {
        return deny(FailureCode::ConcurrentVMExecution);
    }
    allow()
}

pub fn decide_instance_upgrade(input: InstanceUpgradeInput) -> RuleDecision {
    if !input.instance_is_active {
        return deny(FailureCode::InstanceNotActive);
    }
    if !input.target_revision_exists {
        return deny(FailureCode::RevisionNotFound);
    }
    if !input.same_definition {
        return deny(FailureCode::DefinitionMismatch);
    }
    if input.active_runtime_exists {
        return deny(FailureCode::RuntimeActive);
    }
    allow()
}

pub fn plan_instance_delete(input: InstanceDeleteInput) -> DeletePlanDecision {
    if !input.instance_is_active {
        return DeletePlanDecision {
            effect: RuleEffect::Deny,
            audit_obligation: AuditObligation::Required,
            failure_code: Some(FailureCode::InstanceNotActive),
            stop_runtime_required: false,
            detach_resources_required: false,
        };
    }
    DeletePlanDecision {
        effect: RuleEffect::Allow,
        audit_obligation: AuditObligation::Required,
        failure_code: None,
        stop_runtime_required: input.active_runtime_exists,
        detach_resources_required: input.active_attachments_exist,
    }
}

pub fn decide_delete_finalize(
    active_runtime_exists: bool,
    active_attachments_exist: bool,
) -> RuleDecision {
    if active_runtime_exists || active_attachments_exist {
        deny(FailureCode::ResourceInUse)
    } else {
        allow()
    }
}

pub fn decide_resource_delete(input: ResourceDeleteInput) -> RuleDecision {
    if !input.resource_is_active {
        return deny(FailureCode::ResourceNotActive);
    }
    if input.active_attachments_exist {
        return deny(FailureCode::ResourceInUse);
    }
    allow()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EffectPermission;

    #[test]
    fn denies_start_when_runtime_is_active() {
        let decision = decide_agent_start(AgentStartInput {
            instance_is_active: true,
            revision_is_available: true,
            requirements_satisfied: true,
            active_runtime_exists: true,
        });

        assert_eq!(decision.effect, RuleEffect::Deny);
        assert_eq!(decision.effect_permission, EffectPermission::Forbidden);
        assert_eq!(
            decision.failure_code,
            Some(FailureCode::ConcurrentVMExecution)
        );
    }
}
