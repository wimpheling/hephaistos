use crate::proto::hephaistos::v1 as pb;
use anyhow::{Context, Result, bail};
use buffa::{EnumValue, MessageField};
use connectrpc::client::{ClientConfig, HttpClient};
use uuid::Uuid;

#[derive(Clone)]
pub struct Layer1RpcClient {
    identity: pb::IdentityServiceClient<HttpClient>,
    project: pb::ProjectServiceClient<HttpClient>,
    repository: pb::RepositoryServiceClient<HttpClient>,
    agent: pb::AgentServiceClient<HttpClient>,
    agent_definition: pb::AgentDefinitionServiceClient<HttpClient>,
    agent_instance: pb::AgentInstanceServiceClient<HttpClient>,
    resource_provider: pb::ResourceProviderServiceClient<HttpClient>,
    runtime: pb::RuntimeServiceClient<HttpClient>,
    binding: pb::BindingServiceClient<HttpClient>,
    policy: pb::PolicyServiceClient<HttpClient>,
    action: pb::ActionServiceClient<HttpClient>,
    audit: pb::AuditServiceClient<HttpClient>,
    scenario: pb::ScenarioServiceClient<HttpClient>,
}

impl Layer1RpcClient {
    pub fn new(endpoint: &str) -> Result<Self> {
        let http = HttpClient::plaintext();
        let uri = endpoint
            .parse()
            .with_context(|| format!("invalid Connect endpoint {endpoint}"))?;
        let config = ClientConfig::new(uri);
        Ok(Self {
            identity: pb::IdentityServiceClient::new(http.clone(), config.clone()),
            project: pb::ProjectServiceClient::new(http.clone(), config.clone()),
            repository: pb::RepositoryServiceClient::new(http.clone(), config.clone()),
            agent: pb::AgentServiceClient::new(http.clone(), config.clone()),
            agent_definition: pb::AgentDefinitionServiceClient::new(http.clone(), config.clone()),
            agent_instance: pb::AgentInstanceServiceClient::new(http.clone(), config.clone()),
            resource_provider: pb::ResourceProviderServiceClient::new(http.clone(), config.clone()),
            runtime: pb::RuntimeServiceClient::new(http.clone(), config.clone()),
            binding: pb::BindingServiceClient::new(http.clone(), config.clone()),
            policy: pb::PolicyServiceClient::new(http.clone(), config.clone()),
            action: pb::ActionServiceClient::new(http.clone(), config.clone()),
            audit: pb::AuditServiceClient::new(http.clone(), config.clone()),
            scenario: pb::ScenarioServiceClient::new(http, config),
        })
    }

    pub async fn create_user(&self, name: String) -> Result<pb::CreateUserResponse> {
        Ok(self
            .identity
            .create_user(pb::CreateUserRequest {
                metadata: metadata(None),
                name,
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn resolve_user_actor(&self, name: &str) -> Result<pb::Actor> {
        let mut response = self
            .identity
            .resolve_actor(pb::ResolveActorRequest {
                metadata: metadata(None),
                kind: EnumValue::from(pb::IdentityKind::User),
                name: name.to_string(),
                ..Default::default()
            })
            .await?
            .into_owned();
        response
            .actor
            .take()
            .context("IdentityService.ResolveActor returned no actor")
    }

    pub async fn create_project(
        &self,
        actor: pb::Actor,
        name: String,
    ) -> Result<pb::CreateProjectResponse> {
        Ok(self
            .project
            .create_project(pb::CreateProjectRequest {
                auth: auth(actor),
                name,
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn register_repository(
        &self,
        actor: pb::Actor,
        project_id: String,
        name: String,
        path: String,
    ) -> Result<pb::RegisterRepositoryResponse> {
        Ok(self
            .repository
            .register_repository(pb::RegisterRepositoryRequest {
                auth: auth(actor),
                project: selector(project_id),
                name,
                path,
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn register_agent(
        &self,
        actor: pb::Actor,
        name: String,
    ) -> Result<pb::RegisterAgentResponse> {
        Ok(self
            .agent
            .register_agent(pb::RegisterAgentRequest {
                auth: auth(actor),
                name,
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn register_agent_definition(
        &self,
        actor: pb::Actor,
        project: String,
        repository: String,
        source_ref: String,
        manifest_path: String,
    ) -> Result<pb::RegisterAgentDefinitionResponse> {
        Ok(self
            .agent_definition
            .register_agent_definition(pb::RegisterAgentDefinitionRequest {
                auth: auth(actor),
                project: selector(project),
                repository: selector(repository),
                source_ref,
                manifest_path,
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn create_agent_instance(
        &self,
        actor: pb::Actor,
        project: String,
        repository: String,
        definition: String,
        revision: String,
        name: String,
        config_json: String,
    ) -> Result<pb::CreateAgentInstanceResponse> {
        Ok(self
            .agent_instance
            .create_agent_instance(pb::CreateAgentInstanceRequest {
                auth: auth(actor),
                project: selector(project),
                repository: selector(repository),
                agent_definition: selector(definition),
                agent_revision: selector(revision),
                name,
                config_json,
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn upgrade_agent_instance(
        &self,
        actor: pb::Actor,
        project: String,
        repository: String,
        instance: String,
        target_revision: String,
    ) -> Result<pb::UpgradeAgentInstanceResponse> {
        Ok(self
            .agent_instance
            .upgrade_agent_instance(pb::UpgradeAgentInstanceRequest {
                auth: auth(actor),
                project: selector(project),
                repository: selector(repository),
                agent_instance: selector(instance),
                target_revision: selector(target_revision),
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn delete_agent_instance(
        &self,
        actor: pb::Actor,
        project: String,
        instance: String,
    ) -> Result<pb::DeleteAgentInstanceResponse> {
        Ok(self
            .agent_instance
            .delete_agent_instance(pb::DeleteAgentInstanceRequest {
                auth: auth(actor),
                project: selector(project),
                agent_instance: selector(instance),
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn register_resource_provider_definition(
        &self,
        actor: pb::Actor,
        name: String,
        kind: String,
        plugin_ref: String,
        capabilities: Vec<String>,
    ) -> Result<pb::RegisterResourceProviderDefinitionResponse> {
        Ok(self
            .resource_provider
            .register_resource_provider_definition(pb::RegisterResourceProviderDefinitionRequest {
                auth: auth(actor),
                name,
                kind: resource_provider_kind(&kind)?,
                plugin_ref,
                capabilities,
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn create_resource_provider_instance(
        &self,
        actor: pb::Actor,
        project: String,
        definition: String,
        name: String,
        config_json: String,
        secret_refs: Vec<String>,
        ownership: String,
        destroy_with_owner: bool,
    ) -> Result<pb::CreateResourceProviderInstanceResponse> {
        Ok(self
            .resource_provider
            .create_resource_provider_instance(pb::CreateResourceProviderInstanceRequest {
                auth: auth(actor),
                project: selector(project),
                resource_provider_definition: selector(definition),
                name,
                config_json,
                secret_refs,
                ownership: resource_ownership(&ownership)?,
                destroy_with_owner,
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn attach_agent_instance_resource(
        &self,
        actor: pb::Actor,
        project: String,
        agent_instance: String,
        provider_instance: String,
        surface_name: String,
        capabilities: Vec<String>,
    ) -> Result<pb::AttachAgentInstanceResourceResponse> {
        Ok(self
            .resource_provider
            .attach_agent_instance_resource(pb::AttachAgentInstanceResourceRequest {
                auth: auth(actor),
                project: selector(project),
                agent_instance: selector(agent_instance),
                resource_provider_instance: selector(provider_instance),
                surface_name,
                capabilities,
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn delete_resource_provider_instance(
        &self,
        actor: pb::Actor,
        project: String,
        provider_instance: String,
    ) -> Result<pb::DeleteResourceProviderInstanceResponse> {
        Ok(self
            .resource_provider
            .delete_resource_provider_instance(pb::DeleteResourceProviderInstanceRequest {
                auth: auth(actor),
                project: selector(project),
                resource_provider_instance: selector(provider_instance),
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn start_agent(
        &self,
        actor: pb::Actor,
        project: String,
        agent_instance: String,
    ) -> Result<pb::StartAgentResponse> {
        Ok(self
            .runtime
            .start_agent(pb::StartAgentRequest {
                auth: auth(actor),
                project: selector(project),
                agent_instance: selector(agent_instance),
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn stop_runtime(
        &self,
        actor: pb::Actor,
        project: String,
        runtime_instance: String,
    ) -> Result<pb::StopRuntimeResponse> {
        Ok(self
            .runtime
            .stop_runtime(pb::StopRuntimeRequest {
                auth: auth(actor),
                project: selector(project),
                runtime_instance: selector(runtime_instance),
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn create_binding(
        &self,
        actor: pb::Actor,
        subject_kind: String,
        subject_id: String,
        relation: String,
        object_kind: String,
        object_id: String,
    ) -> Result<pb::CreateBindingResponse> {
        Ok(self
            .binding
            .create_binding(pb::CreateBindingRequest {
                auth: auth(actor),
                subject_kind: binding_subject_kind(&subject_kind)?,
                subject: selector(subject_id),
                relation: binding_relation(&relation)?,
                object_kind: binding_object_kind(&object_kind)?,
                object: selector(object_id),
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn attach_policy(
        &self,
        actor: pb::Actor,
        name: String,
        cedar: String,
    ) -> Result<pb::AttachPolicyResponse> {
        Ok(self
            .policy
            .attach_policy(pb::AttachPolicyRequest {
                auth: auth(actor),
                name,
                cedar,
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn explain_policy(
        &self,
        actor: pb::Actor,
        args: ExplainRequest,
    ) -> Result<pb::ExplainPolicyResponse> {
        Ok(self
            .policy
            .explain(pb::ExplainPolicyRequest {
                auth: auth(actor),
                principal_kind: identity_kind(&args.principal_kind)?,
                principal: selector(args.principal_id),
                action: policy_action(&args.action)?,
                resource_kind: resource_kind(&args.resource_kind)?,
                resource: selector(args.resource_id),
                project: selector(args.project_id),
                branch: args.branch,
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn execute_action(
        &self,
        actor: pb::Actor,
        request: pb::ExecuteActionRequest,
    ) -> Result<pb::ExecuteActionResponse> {
        Ok(self
            .action
            .execute_action(pb::ExecuteActionRequest {
                auth: auth(actor),
                metadata: metadata(None),
                ..request
            })
            .await?
            .into_owned())
    }

    pub async fn list_events(
        &self,
        actor: pb::Actor,
        project_id: String,
    ) -> Result<pb::ListEventsResponse> {
        Ok(self
            .audit
            .list_events(pb::ListEventsRequest {
                auth: auth(actor),
                project: selector(project_id),
                metadata: metadata(None),
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn run_scenario(&self, name: String) -> Result<pb::RunScenarioResponse> {
        Ok(self
            .scenario
            .run_scenario(pb::RunScenarioRequest {
                metadata: metadata(None),
                name,
                ..Default::default()
            })
            .await?
            .into_owned())
    }
}

#[derive(Debug, Clone)]
pub struct ExplainRequest {
    pub principal_kind: String,
    pub principal_id: String,
    pub action: String,
    pub resource_kind: String,
    pub resource_id: String,
    pub project_id: String,
    pub branch: String,
}

pub fn action_kind(value: &str) -> Result<EnumValue<pb::ActionKind>> {
    match value {
        "git.commit_files" => Ok(EnumValue::from(pb::ActionKind::GitCommitFiles)),
        other => bail!("unsupported POC action: {other}"),
    }
}

pub fn selector(value: String) -> MessageField<pb::ResourceSelector> {
    let mut selector = pb::ResourceSelector::default();
    if Uuid::parse_str(&value).is_ok() {
        selector.id = value;
    } else {
        selector.name = value;
    }
    MessageField::some(selector)
}

fn auth(actor: pb::Actor) -> MessageField<pb::AuthContext> {
    MessageField::some(pb::AuthContext {
        actor: MessageField::some(actor),
        transport: "cli".to_string(),
        ..Default::default()
    })
}

fn metadata(correlation_id: Option<String>) -> MessageField<pb::RequestMetadata> {
    MessageField::some(pb::RequestMetadata {
        request_id: Uuid::new_v4().to_string(),
        correlation_id: correlation_id.unwrap_or_default(),
        ..Default::default()
    })
}

fn identity_kind(value: &str) -> Result<EnumValue<pb::IdentityKind>> {
    match value {
        "User" | "user" => Ok(EnumValue::from(pb::IdentityKind::User)),
        "Agent" | "agent" => Ok(EnumValue::from(pb::IdentityKind::Agent)),
        other => bail!("unsupported identity kind: {other}"),
    }
}

fn binding_subject_kind(value: &str) -> Result<EnumValue<pb::BindingSubjectKind>> {
    match value {
        "User" | "user" => Ok(EnumValue::from(pb::BindingSubjectKind::User)),
        "Agent" | "agent" => Ok(EnumValue::from(pb::BindingSubjectKind::Agent)),
        other => bail!("unsupported binding subject kind: {other}"),
    }
}

fn binding_object_kind(value: &str) -> Result<EnumValue<pb::BindingObjectKind>> {
    match value {
        "Project" | "project" => Ok(EnumValue::from(pb::BindingObjectKind::Project)),
        other => bail!("unsupported binding object kind: {other}"),
    }
}

fn binding_relation(value: &str) -> Result<EnumValue<pb::BindingRelation>> {
    match value {
        "active_for" => Ok(EnumValue::from(pb::BindingRelation::ActiveFor)),
        other => bail!("unsupported binding relation: {other}"),
    }
}

fn policy_action(value: &str) -> Result<EnumValue<pb::PolicyAction>> {
    match value {
        "repo.read" => Ok(EnumValue::from(pb::PolicyAction::RepoRead)),
        "repo.write" => Ok(EnumValue::from(pb::PolicyAction::RepoWrite)),
        "project.manage" => Ok(EnumValue::from(pb::PolicyAction::ProjectManage)),
        "agent.register" => Ok(EnumValue::from(pb::PolicyAction::AgentRegister)),
        "agent.bind" => Ok(EnumValue::from(pb::PolicyAction::AgentBind)),
        "audit.read" => Ok(EnumValue::from(pb::PolicyAction::AuditRead)),
        "policy.explain" => Ok(EnumValue::from(pb::PolicyAction::PolicyExplain)),
        "scenario.run" => Ok(EnumValue::from(pb::PolicyAction::ScenarioRun)),
        other => bail!("unsupported policy action: {other}"),
    }
}

fn resource_kind(value: &str) -> Result<EnumValue<pb::ResourceKind>> {
    match value {
        "Project" | "project" => Ok(EnumValue::from(pb::ResourceKind::Project)),
        "Repository" | "repository" => Ok(EnumValue::from(pb::ResourceKind::Repository)),
        "Branch" | "branch" => Ok(EnumValue::from(pb::ResourceKind::Branch)),
        "Runtime" | "runtime" => Ok(EnumValue::from(pb::ResourceKind::Runtime)),
        "Asset" | "asset" => Ok(EnumValue::from(pb::ResourceKind::Asset)),
        "SecretRef" | "secret_ref" => Ok(EnumValue::from(pb::ResourceKind::SecretRef)),
        other => bail!("unsupported resource kind: {other}"),
    }
}

fn resource_provider_kind(value: &str) -> Result<EnumValue<pb::ResourceProviderKind>> {
    match value.to_ascii_lowercase().as_str() {
        "sqlite" => Ok(EnumValue::from(pb::ResourceProviderKind::Sqlite)),
        "filesystem" => Ok(EnumValue::from(pb::ResourceProviderKind::Filesystem)),
        "cdn" => Ok(EnumValue::from(pb::ResourceProviderKind::Cdn)),
        "object-store" | "object_store" => {
            Ok(EnumValue::from(pb::ResourceProviderKind::ObjectStore))
        }
        "queue" => Ok(EnumValue::from(pb::ResourceProviderKind::Queue)),
        "vector-store" | "vector_store" => {
            Ok(EnumValue::from(pb::ResourceProviderKind::VectorStore))
        }
        "custom" => Ok(EnumValue::from(pb::ResourceProviderKind::Custom)),
        other => bail!("unsupported resource provider kind: {other}"),
    }
}

fn resource_ownership(value: &str) -> Result<EnumValue<pb::ResourceOwnership>> {
    match value.to_ascii_lowercase().as_str() {
        "exclusive" => Ok(EnumValue::from(pb::ResourceOwnership::Exclusive)),
        "shared" => Ok(EnumValue::from(pb::ResourceOwnership::Shared)),
        other => bail!("unsupported resource ownership: {other}"),
    }
}
