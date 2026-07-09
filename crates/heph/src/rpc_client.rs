use crate::proto::hephaistos::v1 as pb;
use anyhow::{Context, Result};
use buffa::MessageField;
use connectrpc::client::{ClientConfig, HttpClient};

#[derive(Clone)]
pub struct Layer1RpcClient {
    identity: pb::IdentityServiceClient<HttpClient>,
    project: pb::ProjectServiceClient<HttpClient>,
    repository: pb::RepositoryServiceClient<HttpClient>,
    agent: pb::AgentServiceClient<HttpClient>,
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
                kind: "User".to_string(),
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
                actor: MessageField::some(actor),
                name,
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
                actor: MessageField::some(actor),
                project_id,
                name,
                path,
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
                actor: MessageField::some(actor),
                name,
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
                actor: MessageField::some(actor),
                subject_kind,
                subject_id,
                relation,
                object_kind,
                object_id,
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
                actor: MessageField::some(actor),
                name,
                cedar,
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
                actor: MessageField::some(actor),
                principal_kind: args.principal_kind,
                principal_id: args.principal_id,
                action: args.action,
                resource_kind: args.resource_kind,
                resource_id: args.resource_id,
                project_id: args.project_id,
                branch: args.branch,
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
                actor: MessageField::some(actor),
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
                actor: MessageField::some(actor),
                project_id,
                ..Default::default()
            })
            .await?
            .into_owned())
    }

    pub async fn run_scenario(&self, name: String) -> Result<pb::RunScenarioResponse> {
        Ok(self
            .scenario
            .run_scenario(pb::RunScenarioRequest {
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
