use crate::app::{Actor, Layer1};
use crate::db as model;
use crate::proto::hephaistos::v1 as pb;
use crate::scenario;
use anyhow::Result;
use buffa::MessageField;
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
            if request.kind != "User" {
                return Err(ConnectError::new(
                    ErrorCode::InvalidArgument,
                    format!("unsupported POC actor kind {}", request.kind),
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
            let actor = actor_from_field(request.actor)?;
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
            let actor = actor_from_field(request.actor)?;
            let repo = self
                .app
                .register_repository(&actor, &request.project_id, &request.name, &request.path)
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
            let actor = actor_from_field(request.actor)?;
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
            let actor = actor_from_field(request.actor)?;
            let binding = self
                .app
                .create_binding(
                    &actor,
                    &request.subject_kind,
                    &request.subject_id,
                    &request.relation,
                    &request.object_kind,
                    &request.object_id,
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
            let actor = actor_from_field(request.actor)?;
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
            let decision = self
                .app
                .explain_policy(
                    &request.principal_kind,
                    &request.principal_id,
                    &request.action,
                    &request.resource_kind,
                    &request.resource_id,
                    &request.project_id,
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
            if request.action_name != "git.commit_files" {
                return Err(ConnectError::new(
                    ErrorCode::Unimplemented,
                    format!("unsupported action {}", request.action_name),
                ));
            }
            let actor = actor_from_field(request.actor)?;
            let outcome = self
                .app
                .execute_git_commit_files(
                    &actor,
                    &request.project_id,
                    &request.repository_id,
                    &request.agent_id,
                    &request.branch,
                    &request.message,
                )
                .map_err(internal_error)?;
            Response::ok(pb::ExecuteActionResponse {
                action_request_id: outcome.action_request_id,
                decision: MessageField::some(to_pb_decision(outcome.decision)),
                effect_created: outcome.effect_created,
                effect_summary: outcome.effect_summary,
                failure_code: outcome.failure_code,
                ..Default::default()
            })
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
            let events = self
                .app
                .audit_events(Some(&request.project_id))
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

fn actor_from_field(mut field: MessageField<pb::Actor>) -> Result<Actor, ConnectError> {
    let actor = field
        .take()
        .ok_or_else(|| ConnectError::new(ErrorCode::InvalidArgument, "missing actor"))?;
    Ok(Actor {
        identity_id: actor.identity_id,
        kind: actor.kind,
    })
}

fn internal_error(err: anyhow::Error) -> ConnectError {
    ConnectError::new(ErrorCode::Internal, err.to_string())
}

fn to_pb_identity(value: model::Identity) -> pb::Identity {
    pb::Identity {
        id: value.id,
        kind: value.kind,
        display_name: value.display_name,
        ..Default::default()
    }
}

fn to_pb_actor(value: Actor) -> pb::Actor {
    pb::Actor {
        identity_id: value.identity_id,
        kind: value.kind,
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
        subject_kind: value.subject_kind,
        subject_id: value.subject_id,
        relation: value.relation,
        object_kind: value.object_kind,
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
        principal_kind: value.principal_kind,
        principal_id: value.principal_id,
        action: value.action,
        resource_kind: value.resource_kind,
        resource_id: value.resource_id,
        decision: value.decision,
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
        action_name: value.action_name,
        target_resource: value.target_resource,
        decision: value.decision,
        policy_ref: value.policy_ref,
        input_summary: value.input_summary,
        effect_summary: value.effect_summary,
        failure_code: value.failure_code,
        correlation_id: value.correlation_id,
        project_id: value.project_id,
        ..Default::default()
    }
}
