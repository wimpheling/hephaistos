use crate::app::{Actor, Layer1};
use crate::db as model;
use crate::proto::hephaistos::v1 as pb;
use crate::scenario;
use anyhow::Result;
use buffa::{EnumValue, MessageField};
use connectrpc::{
    ConnectError, ErrorCode, RequestContext, Response, Router, Server, ServiceRequest,
    ServiceResult,
};
use std::net::SocketAddr;
use std::sync::Arc;

#[derive(Clone)]
struct RpcLayer1 {
    app: Layer1,
}

pub async fn serve(addr: &str, app: Layer1) -> Result<()> {
    let addr: SocketAddr = addr.parse()?;
    let rpc = Arc::new(RpcLayer1 { app });
    let router = Router::new()
        .add_service::<_, pb::IdentityServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::ProjectServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::RepositoryServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::AgentServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::BindingServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::PolicyServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::ActionServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::AuditServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::ScenarioServiceRegisterMarker>(rpc);
    Server::new(router)
        .serve(addr)
        .await
        .map_err(|err| anyhow::anyhow!(err.to_string()))?;
    Ok(())
}

impl pb::IdentityService for RpcLayer1 {
    fn create_user<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::CreateUserRequest>,
    ) -> impl Future<
        Output = ServiceResult<impl connectrpc::Encodable<pb::CreateUserResponse> + Send + use<'a>>,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let (user, identity) = self
                .app
                .create_user(&request.name)
                .map_err(internal_error)?;
            Response::ok(pb::CreateUserResponse {
                user: MessageField::some(to_pb_user(user)),
                identity: MessageField::some(to_pb_identity(identity)),
                ..Default::default()
            })
        }
    }

    fn resolve_actor<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::ResolveActorRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::ResolveActorResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            if request.kind != pb::IdentityKind::User {
                return Err(ConnectError::new(
                    ErrorCode::InvalidArgument,
                    "only user actor resolution is supported in the POC",
                ));
            }
            let actor = self
                .app
                .actor_for_user(&request.name)
                .map_err(internal_error)?;
            Response::ok(pb::ResolveActorResponse {
                actor: MessageField::some(to_pb_actor(actor)),
                ..Default::default()
            })
        }
    }
}

impl pb::ProjectService for RpcLayer1 {
    fn create_project<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::CreateProjectRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::CreateProjectResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = self
                .app
                .create_project(&actor, &request.name)
                .map_err(internal_error)?;
            Response::ok(pb::CreateProjectResponse {
                project: MessageField::some(to_pb_project(project)),
                ..Default::default()
            })
        }
    }
}

impl pb::RepositoryService for RpcLayer1 {
    fn register_repository<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::RegisterRepositoryRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::RegisterRepositoryResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let repo = self
                .app
                .register_repository(&actor, &project, &request.name, &request.path)
                .map_err(internal_error)?;
            Response::ok(pb::RegisterRepositoryResponse {
                repository: MessageField::some(to_pb_repository(repo)),
                ..Default::default()
            })
        }
    }
}

impl pb::AgentService for RpcLayer1 {
    fn register_agent<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::RegisterAgentRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::RegisterAgentResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let (agent, identity) = self
                .app
                .register_agent(&actor, &request.name)
                .map_err(internal_error)?;
            Response::ok(pb::RegisterAgentResponse {
                agent: MessageField::some(to_pb_agent(agent)),
                identity: MessageField::some(to_pb_identity(identity)),
                ..Default::default()
            })
        }
    }
}

impl pb::BindingService for RpcLayer1 {
    fn create_binding<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::CreateBindingRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::CreateBindingResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let subject = selector_value(request.subject, "subject")?;
            let object = selector_value(request.object, "object")?;
            let binding = self
                .app
                .create_binding(
                    &actor,
                    binding_subject_kind_to_domain(request.subject_kind)?,
                    &subject,
                    binding_relation_to_domain(request.relation)?,
                    binding_object_kind_to_domain(request.object_kind)?,
                    &object,
                )
                .map_err(internal_error)?;
            Response::ok(pb::CreateBindingResponse {
                binding: MessageField::some(to_pb_binding(binding)),
                ..Default::default()
            })
        }
    }
}

impl pb::PolicyService for RpcLayer1 {
    fn attach_policy<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::AttachPolicyRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::AttachPolicyResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let policy = self
                .app
                .attach_policy(&actor, &request.name, &request.cedar)
                .map_err(internal_error)?;
            Response::ok(pb::AttachPolicyResponse {
                policy: MessageField::some(to_pb_policy(policy)),
                ..Default::default()
            })
        }
    }

    fn explain<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::ExplainPolicyRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::ExplainPolicyResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let _actor = auth_from_field(request.auth)?;
            let principal = selector_value(request.principal, "principal")?;
            let resource = selector_value(request.resource, "resource")?;
            let project = selector_value_or_empty(request.project);
            let decision = self
                .app
                .explain_policy(
                    identity_kind_to_domain(request.principal_kind)?,
                    &principal,
                    policy_action_to_domain(request.action)?,
                    resource_kind_to_domain(request.resource_kind)?,
                    &resource,
                    &project,
                    &request.branch,
                )
                .map_err(internal_error)?;
            Response::ok(pb::ExplainPolicyResponse {
                decision: MessageField::some(to_pb_decision(decision)),
                ..Default::default()
            })
        }
    }
}

impl pb::ActionService for RpcLayer1 {
    fn execute_action<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::ExecuteActionRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::ExecuteActionResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            if request.action_kind != pb::ActionKind::GitCommitFiles {
                return Err(ConnectError::new(
                    ErrorCode::Unimplemented,
                    "only git.commit_files is supported in the POC",
                ));
            }
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let repository = selector_value(request.repository, "repository")?;
            let agent = selector_value(request.agent, "agent")?;
            let correlation_id = metadata_correlation_id(request.metadata);
            let outcome = self
                .app
                .execute_git_commit_files(
                    &actor,
                    &project,
                    &repository,
                    &agent,
                    &request.branch,
                    &request.message,
                    correlation_id.as_deref(),
                )
                .map_err(internal_error)?;

            let failure_code = failure_code_from_domain(&outcome.failure_code);
            let mut response = pb::ExecuteActionResponse {
                action_request_id: outcome.action_request_id,
                decision: MessageField::some(to_pb_decision(outcome.decision)),
                effect_created: outcome.effect_created,
                effect_summary: outcome.effect_summary,
                failure_code,
                ..Default::default()
            };
            if !outcome.failure_code.is_empty() {
                response.error = MessageField::some(pb::ErrorInfo {
                    code: failure_code,
                    message: outcome.failure_code,
                    ..Default::default()
                });
            }
            Response::ok(response)
        }
    }
}

impl pb::AuditService for RpcLayer1 {
    fn list_events<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::ListEventsRequest>,
    ) -> impl Future<
        Output = ServiceResult<impl connectrpc::Encodable<pb::ListEventsResponse> + Send + use<'a>>,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let _actor = auth_from_field(request.auth)?;
            let project = selector_value_or_empty(request.project);
            let events = self
                .app
                .audit_events(Some(&project))
                .map_err(internal_error)?
                .into_iter()
                .map(to_pb_event)
                .collect();
            Response::ok(pb::ListEventsResponse {
                events,
                ..Default::default()
            })
        }
    }
}

impl pb::ScenarioService for RpcLayer1 {
    fn run_scenario<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::RunScenarioRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::RunScenarioResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let result = scenario::run_builtin(&request.name).map_err(internal_error)?;
            Response::ok(pb::RunScenarioResponse {
                name: result.name,
                passed: result.passed,
                checks: result.checks,
                events: result.events.into_iter().map(to_pb_event).collect(),
                ..Default::default()
            })
        }
    }
}

fn auth_from_field(mut field: MessageField<pb::AuthContext>) -> Result<Actor, ConnectError> {
    let mut auth = field
        .take()
        .ok_or_else(|| ConnectError::new(ErrorCode::Unauthenticated, "missing auth context"))?;
    let actor = auth
        .actor
        .take()
        .ok_or_else(|| ConnectError::new(ErrorCode::Unauthenticated, "missing actor"))?;
    Ok(Actor {
        identity_id: actor.identity_id,
        kind: identity_kind_to_domain(actor.kind)?.to_string(),
        display_name: actor.display_name,
        transport: if auth.transport.is_empty() {
            "unknown".to_string()
        } else {
            auth.transport
        },
    })
}

fn selector_value(
    mut field: MessageField<pb::ResourceSelector>,
    label: &str,
) -> Result<String, ConnectError> {
    let selector = field.take().ok_or_else(|| {
        ConnectError::new(
            ErrorCode::InvalidArgument,
            format!("missing {label} selector"),
        )
    })?;
    if !selector.id.is_empty() {
        Ok(selector.id)
    } else if !selector.name.is_empty() {
        Ok(selector.name)
    } else {
        Err(ConnectError::new(
            ErrorCode::InvalidArgument,
            format!("{label} selector requires id or name"),
        ))
    }
}

fn selector_value_or_empty(mut field: MessageField<pb::ResourceSelector>) -> String {
    field
        .take()
        .map(|selector| {
            if selector.id.is_empty() {
                selector.name
            } else {
                selector.id
            }
        })
        .unwrap_or_default()
}

fn metadata_correlation_id(mut field: MessageField<pb::RequestMetadata>) -> Option<String> {
    field.take().and_then(|metadata| {
        if metadata.correlation_id.is_empty() {
            None
        } else {
            Some(metadata.correlation_id)
        }
    })
}

fn internal_error(err: anyhow::Error) -> ConnectError {
    ConnectError::new(ErrorCode::Internal, err.to_string())
}

fn to_pb_identity(value: model::Identity) -> pb::Identity {
    pb::Identity {
        id: value.id,
        kind: identity_kind_from_domain(&value.kind),
        display_name: value.display_name,
        ..Default::default()
    }
}

fn to_pb_actor(value: Actor) -> pb::Actor {
    pb::Actor {
        identity_id: value.identity_id,
        kind: identity_kind_from_domain(&value.kind),
        display_name: value.display_name,
        ..Default::default()
    }
}

fn to_pb_user(value: model::User) -> pb::User {
    pb::User {
        id: value.id,
        identity_id: value.identity_id,
        name: value.name,
        ..Default::default()
    }
}

fn to_pb_project(value: model::Project) -> pb::Project {
    pb::Project {
        id: value.id,
        name: value.name,
        owner_identity_id: value.owner_identity_id,
        ..Default::default()
    }
}

fn to_pb_repository(value: model::Repository) -> pb::Repository {
    pb::Repository {
        id: value.id,
        project_id: value.project_id,
        name: value.name,
        path: value.path,
        ..Default::default()
    }
}

fn to_pb_agent(value: model::Agent) -> pb::Agent {
    pb::Agent {
        id: value.id,
        identity_id: value.identity_id,
        name: value.name,
        ..Default::default()
    }
}

fn to_pb_binding(value: model::Binding) -> pb::Binding {
    pb::Binding {
        id: value.id,
        subject_kind: binding_subject_kind_from_domain(&value.subject_kind),
        subject_id: value.subject_id,
        relation: binding_relation_from_domain(&value.relation),
        object_kind: binding_object_kind_from_domain(&value.object_kind),
        object_id: value.object_id,
        revoked: value.revoked,
        ..Default::default()
    }
}

fn to_pb_policy(value: model::PolicyRecord) -> pb::Policy {
    pb::Policy {
        id: value.id,
        name: value.name,
        cedar: value.cedar,
        ..Default::default()
    }
}

fn to_pb_decision(value: model::PolicyDecisionRecord) -> pb::PolicyDecision {
    pb::PolicyDecision {
        id: value.id,
        principal_kind: identity_kind_from_domain(&value.principal_kind),
        principal_id: value.principal_id,
        action: policy_action_from_domain(&value.action),
        resource_kind: resource_kind_from_domain(&value.resource_kind),
        resource_id: value.resource_id,
        decision: decision_effect_from_domain(&value.decision),
        policy_ref: value.policy_ref,
        reason: value.reason,
        ..Default::default()
    }
}

fn to_pb_event(value: model::Event) -> pb::Event {
    pb::Event {
        id: value.id,
        timestamp: value.timestamp,
        actor_identity_id: value.actor_identity_id,
        transport: value.transport,
        action_kind: action_kind_from_domain(&value.action_name),
        target_resource: value.target_resource,
        decision: event_decision_from_domain(&value.decision),
        policy_ref: value.policy_ref,
        input_summary: value.input_summary,
        effect_summary: value.effect_summary,
        failure_code: failure_code_from_domain(&value.failure_code),
        correlation_id: value.correlation_id,
        project_id: value.project_id,
        ..Default::default()
    }
}

fn identity_kind_to_domain(
    value: EnumValue<pb::IdentityKind>,
) -> Result<&'static str, ConnectError> {
    if value == pb::IdentityKind::User {
        Ok("User")
    } else if value == pb::IdentityKind::Agent {
        Ok("Agent")
    } else if value == pb::IdentityKind::Service {
        Ok("Service")
    } else if value == pb::IdentityKind::Transport {
        Ok("Transport")
    } else {
        Err(ConnectError::new(
            ErrorCode::InvalidArgument,
            "unsupported identity kind",
        ))
    }
}

fn binding_subject_kind_to_domain(
    value: EnumValue<pb::BindingSubjectKind>,
) -> Result<&'static str, ConnectError> {
    if value == pb::BindingSubjectKind::User {
        Ok("User")
    } else if value == pb::BindingSubjectKind::Agent {
        Ok("Agent")
    } else {
        Err(ConnectError::new(
            ErrorCode::InvalidArgument,
            "unsupported binding subject kind",
        ))
    }
}

fn binding_object_kind_to_domain(
    value: EnumValue<pb::BindingObjectKind>,
) -> Result<&'static str, ConnectError> {
    if value == pb::BindingObjectKind::Project {
        Ok("Project")
    } else {
        Err(ConnectError::new(
            ErrorCode::InvalidArgument,
            "unsupported binding object kind",
        ))
    }
}

fn binding_relation_to_domain(
    value: EnumValue<pb::BindingRelation>,
) -> Result<&'static str, ConnectError> {
    if value == pb::BindingRelation::ActiveFor {
        Ok("active_for")
    } else {
        Err(ConnectError::new(
            ErrorCode::InvalidArgument,
            "unsupported binding relation",
        ))
    }
}

fn policy_action_to_domain(
    value: EnumValue<pb::PolicyAction>,
) -> Result<&'static str, ConnectError> {
    if value == pb::PolicyAction::RepoRead {
        Ok("repo.read")
    } else if value == pb::PolicyAction::RepoWrite {
        Ok("repo.write")
    } else if value == pb::PolicyAction::ProjectManage {
        Ok("project.manage")
    } else if value == pb::PolicyAction::AgentRegister {
        Ok("agent.register")
    } else if value == pb::PolicyAction::AgentBind {
        Ok("agent.bind")
    } else if value == pb::PolicyAction::AuditRead {
        Ok("audit.read")
    } else if value == pb::PolicyAction::PolicyExplain {
        Ok("policy.explain")
    } else if value == pb::PolicyAction::ScenarioRun {
        Ok("scenario.run")
    } else {
        Err(ConnectError::new(
            ErrorCode::InvalidArgument,
            "unsupported policy action",
        ))
    }
}

fn resource_kind_to_domain(
    value: EnumValue<pb::ResourceKind>,
) -> Result<&'static str, ConnectError> {
    if value == pb::ResourceKind::Project {
        Ok("Project")
    } else if value == pb::ResourceKind::Repository {
        Ok("Repository")
    } else if value == pb::ResourceKind::Branch {
        Ok("Branch")
    } else if value == pb::ResourceKind::Runtime {
        Ok("Runtime")
    } else if value == pb::ResourceKind::Asset {
        Ok("Asset")
    } else if value == pb::ResourceKind::SecretRef {
        Ok("SecretRef")
    } else {
        Err(ConnectError::new(
            ErrorCode::InvalidArgument,
            "unsupported resource kind",
        ))
    }
}

fn identity_kind_from_domain(value: &str) -> EnumValue<pb::IdentityKind> {
    EnumValue::from(match value {
        "User" => pb::IdentityKind::User,
        "Agent" => pb::IdentityKind::Agent,
        "Service" => pb::IdentityKind::Service,
        "Transport" => pb::IdentityKind::Transport,
        _ => pb::IdentityKind::Unspecified,
    })
}

fn binding_subject_kind_from_domain(value: &str) -> EnumValue<pb::BindingSubjectKind> {
    EnumValue::from(match value {
        "User" => pb::BindingSubjectKind::User,
        "Agent" => pb::BindingSubjectKind::Agent,
        _ => pb::BindingSubjectKind::Unspecified,
    })
}

fn binding_object_kind_from_domain(value: &str) -> EnumValue<pb::BindingObjectKind> {
    EnumValue::from(match value {
        "Project" => pb::BindingObjectKind::Project,
        _ => pb::BindingObjectKind::Unspecified,
    })
}

fn binding_relation_from_domain(value: &str) -> EnumValue<pb::BindingRelation> {
    EnumValue::from(match value {
        "active_for" => pb::BindingRelation::ActiveFor,
        _ => pb::BindingRelation::Unspecified,
    })
}

fn policy_action_from_domain(value: &str) -> EnumValue<pb::PolicyAction> {
    EnumValue::from(match value {
        "repo.read" => pb::PolicyAction::RepoRead,
        "repo.write" => pb::PolicyAction::RepoWrite,
        "project.manage" => pb::PolicyAction::ProjectManage,
        "agent.register" => pb::PolicyAction::AgentRegister,
        "agent.bind" => pb::PolicyAction::AgentBind,
        "audit.read" => pb::PolicyAction::AuditRead,
        "policy.explain" => pb::PolicyAction::PolicyExplain,
        "scenario.run" => pb::PolicyAction::ScenarioRun,
        _ => pb::PolicyAction::Unspecified,
    })
}

fn resource_kind_from_domain(value: &str) -> EnumValue<pb::ResourceKind> {
    EnumValue::from(match value {
        "Project" => pb::ResourceKind::Project,
        "Repository" => pb::ResourceKind::Repository,
        "Branch" => pb::ResourceKind::Branch,
        "Runtime" => pb::ResourceKind::Runtime,
        "Asset" => pb::ResourceKind::Asset,
        "SecretRef" => pb::ResourceKind::SecretRef,
        _ => pb::ResourceKind::Unspecified,
    })
}

fn decision_effect_from_domain(value: &str) -> EnumValue<pb::PolicyDecisionEffect> {
    EnumValue::from(match value {
        "Allow" => pb::PolicyDecisionEffect::Allow,
        "Deny" => pb::PolicyDecisionEffect::Deny,
        _ => pb::PolicyDecisionEffect::Unspecified,
    })
}

fn event_decision_from_domain(value: &str) -> EnumValue<pb::EventDecision> {
    EnumValue::from(match value {
        "Requested" => pb::EventDecision::Requested,
        "Succeeded" => pb::EventDecision::Succeeded,
        "Denied" => pb::EventDecision::Denied,
        "Failed" => pb::EventDecision::Failed,
        _ => pb::EventDecision::Unspecified,
    })
}

fn failure_code_from_domain(value: &str) -> EnumValue<pb::FailureCode> {
    EnumValue::from(match value {
        "PolicyDenied" => pb::FailureCode::PolicyDenied,
        "UnboundAgent" => pb::FailureCode::UnboundAgent,
        "NotFound" => pb::FailureCode::NotFound,
        "InvalidArgument" => pb::FailureCode::InvalidArgument,
        "Internal" => pb::FailureCode::Internal,
        _ => pb::FailureCode::Unspecified,
    })
}

fn action_kind_from_domain(value: &str) -> EnumValue<pb::ActionKind> {
    EnumValue::from(match value {
        "git.commit_files" => pb::ActionKind::GitCommitFiles,
        "project.create" => pb::ActionKind::ProjectCreate,
        "repo.register" => pb::ActionKind::RepoRegister,
        "agent.register" => pb::ActionKind::AgentRegister,
        "binding.create" => pb::ActionKind::BindingCreate,
        "policy.attach" => pb::ActionKind::PolicyAttach,
        _ => pb::ActionKind::Unspecified,
    })
}
