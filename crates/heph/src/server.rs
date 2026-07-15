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
        .add_service::<_, pb::AgentDefinitionServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::AgentInstanceServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::ResourceProviderServiceRegisterMarker>(rpc.clone())
        .add_service::<_, pb::RuntimeServiceRegisterMarker>(rpc.clone())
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

impl pb::AgentDefinitionService for RpcLayer1 {
    fn register_agent_definition<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::RegisterAgentDefinitionRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::RegisterAgentDefinitionResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let repository = selector_value(request.repository, "repository")?;
            let (definition, revision) = self
                .app
                .register_agent_definition(
                    &actor,
                    &project,
                    &repository,
                    &request.source_ref,
                    &request.manifest_path,
                )
                .map_err(internal_error)?;
            Response::ok(pb::RegisterAgentDefinitionResponse {
                agent_definition: MessageField::some(to_pb_agent_definition(definition)),
                agent_revision: MessageField::some(to_pb_agent_revision(revision)),
                ..Default::default()
            })
        }
    }
}

impl pb::AgentInstanceService for RpcLayer1 {
    fn create_agent_instance<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::CreateAgentInstanceRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::CreateAgentInstanceResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let repository = selector_value(request.repository, "repository")?;
            let definition = selector_value(request.agent_definition, "agent definition")?;
            let revision = selector_value(request.agent_revision, "agent revision")?;
            let (instance, identity) = self
                .app
                .create_agent_instance(
                    &actor,
                    &project,
                    &repository,
                    &definition,
                    &revision,
                    &request.name,
                    &request.config_json,
                )
                .map_err(internal_error)?;
            Response::ok(pb::CreateAgentInstanceResponse {
                agent_instance: MessageField::some(to_pb_agent_instance(instance)),
                identity: MessageField::some(to_pb_identity(identity)),
                ..Default::default()
            })
        }
    }

    fn upgrade_agent_instance<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::UpgradeAgentInstanceRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::UpgradeAgentInstanceResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let repository = selector_value(request.repository, "repository")?;
            let instance = selector_value(request.agent_instance, "agent instance")?;
            let target = selector_value(request.target_revision, "target revision")?;
            let (instance, previous, target) = self
                .app
                .upgrade_agent_instance(&actor, &project, &repository, &instance, &target)
                .map_err(internal_error)?;
            Response::ok(pb::UpgradeAgentInstanceResponse {
                agent_instance: MessageField::some(to_pb_agent_instance(instance)),
                previous_revision: MessageField::some(to_pb_agent_revision(previous)),
                target_revision: MessageField::some(to_pb_agent_revision(target)),
                ..Default::default()
            })
        }
    }

    fn delete_agent_instance<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::DeleteAgentInstanceRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::DeleteAgentInstanceResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let instance = selector_value(request.agent_instance, "agent instance")?;
            let outcome = self
                .app
                .delete_agent_instance(&actor, &project, &instance)
                .map_err(internal_error)?;
            Response::ok(pb::DeleteAgentInstanceResponse {
                agent_instance: MessageField::some(to_pb_agent_instance(outcome.instance)),
                destroyed_resource_instance_ids: outcome.destroyed_resource_instance_ids,
                retained_resource_instance_ids: outcome.retained_resource_instance_ids,
                ..Default::default()
            })
        }
    }
}

impl pb::ResourceProviderService for RpcLayer1 {
    fn register_resource_provider_definition<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::RegisterResourceProviderDefinitionRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::RegisterResourceProviderDefinitionResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let kind = resource_provider_kind_to_domain(request.kind)?;
            let definition = self
                .app
                .register_resource_provider_definition(
                    &actor,
                    &request.name,
                    kind,
                    &request.plugin_ref,
                    &request.capabilities,
                )
                .map_err(internal_error)?;
            Response::ok(pb::RegisterResourceProviderDefinitionResponse {
                resource_provider_definition: MessageField::some(
                    to_pb_resource_provider_definition(definition),
                ),
                ..Default::default()
            })
        }
    }

    fn create_resource_provider_instance<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::CreateResourceProviderInstanceRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::CreateResourceProviderInstanceResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let definition = selector_value(
                request.resource_provider_definition,
                "resource provider definition",
            )?;
            let instance = self
                .app
                .create_resource_provider_instance(
                    &actor,
                    &project,
                    &definition,
                    &request.name,
                    &request.config_json,
                    &request.secret_refs,
                    resource_ownership_to_domain(request.ownership)?,
                    request.destroy_with_owner,
                )
                .map_err(internal_error)?;
            Response::ok(pb::CreateResourceProviderInstanceResponse {
                resource_provider_instance: MessageField::some(to_pb_resource_provider_instance(
                    instance,
                )),
                ..Default::default()
            })
        }
    }

    fn attach_agent_instance_resource<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::AttachAgentInstanceResourceRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::AttachAgentInstanceResourceResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let agent_instance = selector_value(request.agent_instance, "agent instance")?;
            let provider_instance = selector_value(
                request.resource_provider_instance,
                "resource provider instance",
            )?;
            let attachment = self
                .app
                .attach_agent_instance_resource(
                    &actor,
                    &project,
                    &agent_instance,
                    &provider_instance,
                    &request.surface_name,
                    &request.capabilities,
                )
                .map_err(internal_error)?;
            Response::ok(pb::AttachAgentInstanceResourceResponse {
                attachment: MessageField::some(to_pb_agent_instance_resource_attachment(
                    attachment,
                )),
                ..Default::default()
            })
        }
    }

    fn delete_resource_provider_instance<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::DeleteResourceProviderInstanceRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::DeleteResourceProviderInstanceResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let provider_instance = selector_value(
                request.resource_provider_instance,
                "resource provider instance",
            )?;
            let instance = self
                .app
                .delete_resource_provider_instance(&actor, &project, &provider_instance)
                .map_err(internal_error)?;
            Response::ok(pb::DeleteResourceProviderInstanceResponse {
                resource_provider_instance: MessageField::some(to_pb_resource_provider_instance(
                    instance,
                )),
                ..Default::default()
            })
        }
    }
}

impl pb::RuntimeService for RpcLayer1 {
    fn start_agent<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::StartAgentRequest>,
    ) -> impl Future<
        Output = ServiceResult<impl connectrpc::Encodable<pb::StartAgentResponse> + Send + use<'a>>,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let agent_instance = selector_value(request.agent_instance, "agent instance")?;
            let outcome = self
                .app
                .start_agent(&actor, &project, &agent_instance)
                .map_err(internal_error)?;
            let failure_code = failure_code_from_domain(&outcome.failure_code);
            let mut response = pb::StartAgentResponse {
                runtime_instance: outcome.runtime.map(to_pb_runtime_instance).into(),
                agent_run: outcome.run.map(to_pb_agent_run).into(),
                started: outcome.started,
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

    fn stop_runtime<'a>(
        &'a self,
        _ctx: RequestContext,
        request: ServiceRequest<'_, pb::StopRuntimeRequest>,
    ) -> impl Future<
        Output = ServiceResult<
            impl connectrpc::Encodable<pb::StopRuntimeResponse> + Send + use<'a>,
        >,
    > + Send {
        async move {
            let request = request.to_owned_message();
            let actor = auth_from_field(request.auth)?;
            let project = selector_value(request.project, "project")?;
            let runtime_instance = selector_value(request.runtime_instance, "runtime instance")?;
            let (runtime, run) = self
                .app
                .stop_runtime(&actor, &project, &runtime_instance)
                .map_err(internal_error)?;
            Response::ok(pb::StopRuntimeResponse {
                runtime_instance: MessageField::some(to_pb_runtime_instance(runtime)),
                agent_run: run.map(to_pb_agent_run).into(),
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

fn to_pb_agent_definition(value: model::AgentDefinition) -> pb::AgentDefinition {
    pb::AgentDefinition {
        id: value.id,
        repository_id: value.repository_id,
        name: value.name,
        manifest_path: value.manifest_path,
        created_at: value.created_at,
        ..Default::default()
    }
}

fn to_pb_agent_revision(value: model::AgentRevision) -> pb::AgentRevision {
    pb::AgentRevision {
        id: value.id,
        agent_definition_id: value.agent_definition_id,
        source_ref: value.source_ref,
        commit_oid: value.commit_oid,
        manifest_blob_oid: value.manifest_blob_oid,
        entrypoint: value.entrypoint,
        runtime_profile: value.runtime_profile,
        required_resources: value
            .required_resources
            .into_iter()
            .map(|resource| pb::RequiredResource {
                surface: resource.surface,
                provider_kind: resource_provider_kind_from_domain(&resource.provider_kind),
                capabilities: resource.capabilities,
                ..Default::default()
            })
            .collect(),
        imported_at: value.imported_at,
        ..Default::default()
    }
}

fn to_pb_agent_instance(value: model::AgentInstance) -> pb::AgentInstance {
    pb::AgentInstance {
        id: value.id,
        agent_revision_id: value.agent_revision_id,
        project_id: value.project_id,
        identity_id: value.identity_id,
        name: value.name,
        config_json: value.config_json,
        status: agent_instance_status_from_domain(&value.status),
        created_at: value.created_at,
        deleted_at: value.deleted_at,
        ..Default::default()
    }
}

fn to_pb_resource_provider_definition(
    value: model::ResourceProviderDefinition,
) -> pb::ResourceProviderDefinition {
    pb::ResourceProviderDefinition {
        id: value.id,
        name: value.name,
        kind: resource_provider_kind_from_domain(&value.kind),
        plugin_ref: value.plugin_ref,
        capabilities: value.capabilities,
        ..Default::default()
    }
}

fn to_pb_resource_provider_instance(
    value: model::ResourceProviderInstance,
) -> pb::ResourceProviderInstance {
    pb::ResourceProviderInstance {
        id: value.id,
        resource_provider_definition_id: value.resource_provider_definition_id,
        project_id: value.project_id,
        name: value.name,
        config_json: value.config_json,
        secret_refs: value.secret_refs,
        ownership: resource_ownership_from_domain(&value.ownership),
        destroy_with_owner: value.destroy_with_owner,
        status: resource_provider_instance_status_from_domain(&value.status),
        handle_json: value.handle_json,
        created_at: value.created_at,
        destroyed_at: value.destroyed_at,
        ..Default::default()
    }
}

fn to_pb_agent_instance_resource_attachment(
    value: model::AgentInstanceResourceAttachment,
) -> pb::AgentInstanceResourceAttachment {
    pb::AgentInstanceResourceAttachment {
        id: value.id,
        agent_instance_id: value.agent_instance_id,
        resource_provider_instance_id: value.resource_provider_instance_id,
        surface_name: value.surface_name,
        capabilities: value.capabilities,
        status: value.status,
        attached_at: value.attached_at,
        detached_at: value.detached_at,
        ..Default::default()
    }
}

fn to_pb_runtime_instance(value: model::RuntimeInstance) -> pb::RuntimeInstance {
    pb::RuntimeInstance {
        id: value.id,
        agent_instance_id: value.agent_instance_id,
        agent_revision_id: value.agent_revision_id,
        backend: value.backend,
        workspace_path: value.workspace_path,
        status: runtime_instance_status_from_domain(&value.status),
        started_at: value.started_at,
        stopped_at: value.stopped_at,
        failure_reason: value.failure_reason,
        ..Default::default()
    }
}

fn to_pb_agent_run(value: model::AgentRun) -> pb::AgentRun {
    pb::AgentRun {
        id: value.id,
        runtime_instance_id: value.runtime_instance_id,
        agent_instance_id: value.agent_instance_id,
        agent_revision_id: value.agent_revision_id,
        status: agent_run_status_from_domain(&value.status),
        process_id: value.process_id.unwrap_or_default(),
        started_at: value.started_at,
        finished_at: value.finished_at,
        exit_code: value.exit_code.unwrap_or_default(),
        failure_reason: value.failure_reason,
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

fn resource_provider_kind_to_domain(
    value: EnumValue<pb::ResourceProviderKind>,
) -> Result<&'static str, ConnectError> {
    if value == pb::ResourceProviderKind::Sqlite {
        Ok("SQLite")
    } else if value == pb::ResourceProviderKind::Filesystem {
        Ok("Filesystem")
    } else if value == pb::ResourceProviderKind::Cdn {
        Ok("CDN")
    } else if value == pb::ResourceProviderKind::ObjectStore {
        Ok("ObjectStore")
    } else if value == pb::ResourceProviderKind::Queue {
        Ok("Queue")
    } else if value == pb::ResourceProviderKind::VectorStore {
        Ok("VectorStore")
    } else if value == pb::ResourceProviderKind::Custom {
        Ok("Custom")
    } else {
        Err(ConnectError::new(
            ErrorCode::InvalidArgument,
            "unsupported resource provider kind",
        ))
    }
}

fn resource_ownership_to_domain(
    value: EnumValue<pb::ResourceOwnership>,
) -> Result<&'static str, ConnectError> {
    if value == pb::ResourceOwnership::Exclusive {
        Ok("Exclusive")
    } else if value == pb::ResourceOwnership::Shared {
        Ok("Shared")
    } else {
        Err(ConnectError::new(
            ErrorCode::InvalidArgument,
            "resource ownership is required",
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
        "ConcurrentVMExecution" => pb::FailureCode::ConcurrentVmExecution,
        "RevisionNotFound" => pb::FailureCode::RevisionNotFound,
        "RevisionNotImmutable" => pb::FailureCode::RevisionNotImmutable,
        "InstanceNotActive" => pb::FailureCode::InstanceNotActive,
        "MissingRequiredResources" => pb::FailureCode::MissingRequiredResources,
        "CapabilityDenied" => pb::FailureCode::CapabilityDenied,
        "ResourceScopeMismatch" => pb::FailureCode::ResourceScopeMismatch,
        "RuntimeActive" => pb::FailureCode::RuntimeActive,
        "DefinitionMismatch" => pb::FailureCode::DefinitionMismatch,
        "ResourceInUse" => pb::FailureCode::ResourceInUse,
        "ResourceNotActive" => pb::FailureCode::ResourceNotActive,
        "RevisionMismatch" => pb::FailureCode::RevisionMismatch,
        _ => pb::FailureCode::Unspecified,
    })
}

fn resource_provider_kind_from_domain(value: &str) -> EnumValue<pb::ResourceProviderKind> {
    EnumValue::from(match value {
        "SQLite" => pb::ResourceProviderKind::Sqlite,
        "Filesystem" => pb::ResourceProviderKind::Filesystem,
        "CDN" => pb::ResourceProviderKind::Cdn,
        "ObjectStore" => pb::ResourceProviderKind::ObjectStore,
        "Queue" => pb::ResourceProviderKind::Queue,
        "VectorStore" => pb::ResourceProviderKind::VectorStore,
        "Custom" => pb::ResourceProviderKind::Custom,
        _ => pb::ResourceProviderKind::Unspecified,
    })
}

fn agent_instance_status_from_domain(value: &str) -> EnumValue<pb::AgentInstanceStatus> {
    EnumValue::from(match value {
        "Active" => pb::AgentInstanceStatus::Active,
        "Deleting" => pb::AgentInstanceStatus::Deleting,
        "Deleted" => pb::AgentInstanceStatus::Deleted,
        _ => pb::AgentInstanceStatus::Unspecified,
    })
}

fn resource_ownership_from_domain(value: &str) -> EnumValue<pb::ResourceOwnership> {
    EnumValue::from(match value {
        "Exclusive" => pb::ResourceOwnership::Exclusive,
        "Shared" => pb::ResourceOwnership::Shared,
        _ => pb::ResourceOwnership::Unspecified,
    })
}

fn resource_provider_instance_status_from_domain(
    value: &str,
) -> EnumValue<pb::ResourceProviderInstanceStatus> {
    EnumValue::from(match value {
        "Ready" => pb::ResourceProviderInstanceStatus::Ready,
        "Retained" => pb::ResourceProviderInstanceStatus::Retained,
        "Destroyed" => pb::ResourceProviderInstanceStatus::Destroyed,
        "Failed" => pb::ResourceProviderInstanceStatus::Failed,
        _ => pb::ResourceProviderInstanceStatus::Unspecified,
    })
}

fn runtime_instance_status_from_domain(value: &str) -> EnumValue<pb::RuntimeInstanceStatus> {
    EnumValue::from(match value {
        "Provisioning" => pb::RuntimeInstanceStatus::Provisioning,
        "Active" => pb::RuntimeInstanceStatus::Active,
        "Stopped" => pb::RuntimeInstanceStatus::Stopped,
        "Failed" => pb::RuntimeInstanceStatus::Failed,
        _ => pb::RuntimeInstanceStatus::Unspecified,
    })
}

fn agent_run_status_from_domain(value: &str) -> EnumValue<pb::AgentRunStatus> {
    EnumValue::from(match value {
        "Starting" => pb::AgentRunStatus::Starting,
        "Running" => pb::AgentRunStatus::Running,
        "Completed" => pb::AgentRunStatus::Completed,
        "Stopped" => pb::AgentRunStatus::Stopped,
        "Failed" => pb::AgentRunStatus::Failed,
        _ => pb::AgentRunStatus::Unspecified,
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
        "agent_revision.import" => pb::ActionKind::AgentDefinitionRegister,
        "agent_instance.create" => pb::ActionKind::AgentInstanceCreate,
        "resource_provider_definition.register" => {
            pb::ActionKind::ResourceProviderDefinitionRegister
        }
        "resource_provider_instance.create" => pb::ActionKind::ResourceProviderInstanceCreate,
        "agent_instance_resource.attach" => pb::ActionKind::AgentInstanceResourceAttach,
        "agent.start" => pb::ActionKind::AgentStart,
        "runtime.stop" => pb::ActionKind::RuntimeStop,
        "agent_instance.upgrade" => pb::ActionKind::AgentInstanceUpgrade,
        "agent_instance.delete" => pb::ActionKind::AgentInstanceDelete,
        "resource_provider_instance.delete" => pb::ActionKind::ResourceProviderInstanceDelete,
        _ => pb::ActionKind::Unspecified,
    })
}
