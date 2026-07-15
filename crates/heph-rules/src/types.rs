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
    AgentDefinitionRegister,
    AgentInstanceCreate,
    ResourceProviderDefinitionRegister,
    ResourceProviderInstanceCreate,
    ResourceProviderInstanceDelete,
    AgentInstanceResourceAttach,
    AgentInstanceUpgrade,
    AgentInstanceDelete,
    AgentStart,
    RuntimeStop,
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
    ConcurrentVMExecution,
    RevisionNotFound,
    RevisionNotImmutable,
    InstanceNotActive,
    MissingRequiredResources,
    CapabilityDenied,
    ResourceScopeMismatch,
    RuntimeActive,
    DefinitionMismatch,
    ResourceInUse,
    ResourceNotActive,
    RevisionMismatch,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstanceCreateInput {
    pub revision_exists: bool,
    pub revision_is_immutable: bool,
    pub config_is_valid: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceAttachInput {
    pub instance_is_active: bool,
    pub same_project: bool,
    pub provider_is_ready: bool,
    pub surface_is_declared: bool,
    pub surface_is_unattached: bool,
    pub capabilities_allowed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeActivationInput {
    pub runtime_revision_matches_instance: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentStartInput {
    pub instance_is_active: bool,
    pub revision_is_available: bool,
    pub requirements_satisfied: bool,
    pub active_runtime_exists: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstanceUpgradeInput {
    pub instance_is_active: bool,
    pub target_revision_exists: bool,
    pub same_definition: bool,
    pub active_runtime_exists: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstanceDeleteInput {
    pub instance_is_active: bool,
    pub active_runtime_exists: bool,
    pub active_attachments_exist: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceDeleteInput {
    pub resource_is_active: bool,
    pub active_attachments_exist: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeletePlanDecision {
    pub effect: RuleEffect,
    pub audit_obligation: AuditObligation,
    pub failure_code: Option<FailureCode>,
    pub stop_runtime_required: bool,
    pub detach_resources_required: bool,
}
