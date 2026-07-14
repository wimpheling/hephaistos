use crate::db::{
    ActionRequest, Agent, Binding, Event, Identity, PolicyDecisionRecord, PolicyRecord, Project,
    Repository, Store, User, new_id, now_rfc3339,
};
use crate::policy::{self, PolicyRequest};
use crate::rules::{
    self, ActionKind, AuditObligation, EffectPermission, ExternalPolicyDecision, FailureCode,
    IdentityKind, ResourceKind, RuleEffect, RuleInput,
};
use anyhow::{Context, bail};

#[derive(Debug, Clone)]
pub struct Actor {
    pub identity_id: String,
    pub kind: String,
    pub display_name: String,
    pub transport: String,
}

#[derive(Debug, Clone)]
pub struct ActionOutcome {
    pub action_request_id: String,
    pub decision: PolicyDecisionRecord,
    pub effect_created: bool,
    pub effect_summary: String,
    pub failure_code: String,
}

#[derive(Clone)]
pub struct Layer1 {
    store: Store,
}

impl Layer1 {
    pub fn open(path: impl AsRef<std::path::Path>) -> anyhow::Result<Self> {
        Ok(Self {
            store: Store::open(path)?,
        })
    }

    pub fn in_memory() -> anyhow::Result<Self> {
        Ok(Self {
            store: Store::in_memory()?,
        })
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn create_user(&self, name: &str) -> anyhow::Result<(User, Identity)> {
        self.store.create_user(name)
    }

    pub fn actor_for_user(&self, name: &str) -> anyhow::Result<Actor> {
        let user = self.store.user_by_name(name)?;
        Ok(Actor {
            identity_id: user.identity_id,
            kind: "User".to_string(),
            display_name: user.name,
            transport: "cli".to_string(),
        })
    }

    pub fn create_project(&self, actor: &Actor, name: &str) -> anyhow::Result<Project> {
        let project = self.store.create_project(name, &actor.identity_id)?;
        self.record_event(EventInput {
            actor,
            action_name: "project.create",
            target_resource: &format!("Project:{}", project.name),
            decision: "Succeeded",
            policy_ref: "",
            input_summary: &format!("name={}", project.name),
            effect_summary: "project registered",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok(project)
    }

    pub fn register_repository(
        &self,
        actor: &Actor,
        project: &str,
        name: &str,
        path: &str,
    ) -> anyhow::Result<Repository> {
        let project = self.store.project_by_name_or_id(project)?;
        let repo = self.store.register_repository(&project.id, name, path)?;
        self.record_event(EventInput {
            actor,
            action_name: "repo.register",
            target_resource: &format!("Repository:{}", repo.name),
            decision: "Succeeded",
            policy_ref: "",
            input_summary: &format!(
                "project={}, name={}, path={}",
                project.name, repo.name, path
            ),
            effect_summary: "repository registered",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok(repo)
    }

    pub fn register_agent(&self, actor: &Actor, name: &str) -> anyhow::Result<(Agent, Identity)> {
        let (agent, identity) = self.store.register_agent(name)?;
        self.record_event(EventInput {
            actor,
            action_name: "agent.register",
            target_resource: &format!("Agent:{}", agent.name),
            decision: "Succeeded",
            policy_ref: "",
            input_summary: &format!("name={}", agent.name),
            effect_summary: "agent registered",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: "",
        })?;
        Ok((agent, identity))
    }

    pub fn create_binding(
        &self,
        actor: &Actor,
        subject_kind: &str,
        subject: &str,
        relation: &str,
        object_kind: &str,
        object: &str,
    ) -> anyhow::Result<Binding> {
        let (subject_id, subject_label) = self.resolve_subject(subject_kind, subject)?;
        let (object_id, object_label, project_id) = self.resolve_object(object_kind, object)?;
        let binding = self.store.create_binding(
            subject_kind,
            &subject_id,
            relation,
            object_kind,
            &object_id,
        )?;
        self.record_event(EventInput {
            actor,
            action_name: "binding.create",
            target_resource: &format!(
                "{subject_kind}:{subject_label}->{object_kind}:{object_label}"
            ),
            decision: "Succeeded",
            policy_ref: "",
            input_summary: relation,
            effect_summary: "binding created",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project_id,
        })?;
        Ok(binding)
    }

    pub fn attach_policy(
        &self,
        actor: &Actor,
        name: &str,
        cedar: &str,
    ) -> anyhow::Result<PolicyRecord> {
        policy::validate_policy(cedar).context("invalid Cedar policy")?;
        let policy = self.store.attach_policy(name, cedar)?;
        self.record_event(EventInput {
            actor,
            action_name: "policy.attach",
            target_resource: &format!("Policy:{}", policy.name),
            decision: "Succeeded",
            policy_ref: &policy.name,
            input_summary: &format!("name={}", policy.name),
            effect_summary: "policy attached",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: "",
        })?;
        Ok(policy)
    }

    pub fn explain_policy(
        &self,
        principal_kind: &str,
        principal_id: &str,
        action: &str,
        resource_kind: &str,
        resource_id: &str,
        project_id: &str,
        branch: &str,
    ) -> anyhow::Result<PolicyDecisionRecord> {
        policy::evaluate(
            &self.store,
            PolicyRequest {
                principal_kind: principal_kind.to_string(),
                principal_id: principal_id.to_string(),
                action: action.to_string(),
                resource_kind: resource_kind.to_string(),
                resource_id: resource_id.to_string(),
                project_id: project_id.to_string(),
                branch: branch.to_string(),
            },
        )
    }

    pub fn execute_git_commit_files(
        &self,
        actor: &Actor,
        project: &str,
        repository: &str,
        agent: &str,
        branch: &str,
        message: &str,
        correlation_id: Option<&str>,
    ) -> anyhow::Result<ActionOutcome> {
        let action_request_id = correlation_id
            .filter(|value| !value.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(new_id);
        let project = self.store.project_by_name_or_id(project)?;
        let repo = self
            .store
            .repository_by_name_or_id(&project.id, repository)?;
        let agent = self.store.agent_by_name_or_id(agent)?;
        let target = format!("Repository:{}:{}", repo.name, branch);

        let bound = self.store.has_active_binding(
            "Agent",
            &agent.id,
            "active_for",
            "Project",
            &project.id,
        )?;

        let decision = if bound {
            self.explain_policy(
                "Agent",
                &agent.name,
                "repo.write",
                "Repository",
                &repo.name,
                &project.id,
                branch,
            )?
        } else {
            let decision = PolicyDecisionRecord {
                id: new_id(),
                principal_kind: "Agent".to_string(),
                principal_id: agent.name.clone(),
                action: "repo.write".to_string(),
                resource_kind: "Repository".to_string(),
                resource_id: repo.name.clone(),
                decision: "Deny".to_string(),
                policy_ref: "binding".to_string(),
                reason: "missing active Agent->Project binding".to_string(),
            };
            self.store.insert_policy_decision(&decision)?;
            decision
        };

        let rule_decision = rules::decide_action(RuleInput {
            actor_kind: IdentityKind::Agent,
            action_kind: ActionKind::GitCommitFiles,
            resource_kind: ResourceKind::Repository,
            has_active_binding: bound,
            external_policy_decision: external_policy_decision(&decision),
        });
        debug_assert_eq!(rule_decision.audit_obligation, AuditObligation::Required);

        let (effect_created, effect_summary, failure_code, event_decision) =
            if rule_decision.effect_permission == EffectPermission::Allowed {
                (
                    true,
                    format!("mock commit on {}/{}", repo.name, branch),
                    String::new(),
                    "Succeeded",
                )
            } else {
                (
                    false,
                    String::new(),
                    failure_code_text(rule_decision.failure_code),
                    "Denied",
                )
            };
        debug_assert_eq!(
            effect_created,
            rule_decision.effect == RuleEffect::Allow
                && rule_decision.effect_permission == EffectPermission::Allowed
        );

        self.record_action_request(ActionRequestInput {
            id: &action_request_id,
            actor,
            action_name: "git.commit_files",
            project_id: &project.id,
            repository_id: &repo.id,
            agent_id: &agent.id,
            branch,
            status: event_decision,
        })?;

        self.record_event(EventInput {
            actor,
            action_name: "git.commit_files",
            target_resource: &target,
            decision: event_decision,
            policy_ref: &decision.policy_ref,
            input_summary: &redact(&format!(
                "agent={}, repo={}, branch={}, message={}",
                agent.name, repo.name, branch, message
            )),
            effect_summary: &effect_summary,
            failure_code: &failure_code,
            correlation_id: &action_request_id,
            project_id: &project.id,
        })?;

        Ok(ActionOutcome {
            action_request_id,
            decision,
            effect_created,
            effect_summary,
            failure_code,
        })
    }

    pub fn audit_events(&self, project: Option<&str>) -> anyhow::Result<Vec<Event>> {
        let project_id = match project {
            Some(value) if !value.is_empty() => self.store.project_by_name_or_id(value)?.id,
            _ => String::new(),
        };
        self.store.events_for_project(&project_id)
    }

    fn resolve_subject(&self, kind: &str, value: &str) -> anyhow::Result<(String, String)> {
        match kind {
            "Agent" => {
                let agent = self.store.agent_by_name_or_id(value)?;
                Ok((agent.id, agent.name))
            }
            "User" => {
                let user = self.store.user_by_name(value)?;
                Ok((user.identity_id, user.name))
            }
            other => bail!("unsupported binding subject kind: {other}"),
        }
    }

    fn resolve_object(&self, kind: &str, value: &str) -> anyhow::Result<(String, String, String)> {
        match kind {
            "Project" => {
                let project = self.store.project_by_name_or_id(value)?;
                Ok((project.id.clone(), project.name, project.id))
            }
            other => bail!("unsupported binding object kind: {other}"),
        }
    }

    fn record_event(&self, input: EventInput<'_>) -> anyhow::Result<()> {
        let event = Event {
            id: new_id(),
            timestamp: now_rfc3339(),
            actor_identity_id: input.actor.identity_id.to_string(),
            transport: input.actor.transport.to_string(),
            action_name: input.action_name.to_string(),
            target_resource: input.target_resource.to_string(),
            decision: input.decision.to_string(),
            policy_ref: input.policy_ref.to_string(),
            input_summary: input.input_summary.to_string(),
            effect_summary: input.effect_summary.to_string(),
            failure_code: input.failure_code.to_string(),
            correlation_id: input.correlation_id.to_string(),
            project_id: input.project_id.to_string(),
        };
        self.store.insert_event(&event)
    }

    fn record_action_request(&self, input: ActionRequestInput<'_>) -> anyhow::Result<()> {
        self.store.insert_action_request(&ActionRequest {
            id: input.id.to_string(),
            created_at: now_rfc3339(),
            actor_identity_id: input.actor.identity_id.to_string(),
            action_name: input.action_name.to_string(),
            project_id: input.project_id.to_string(),
            repository_id: input.repository_id.to_string(),
            agent_id: input.agent_id.to_string(),
            branch: input.branch.to_string(),
            status: input.status.to_string(),
        })
    }
}

fn external_policy_decision(decision: &PolicyDecisionRecord) -> ExternalPolicyDecision {
    if decision.decision == "Allow" {
        ExternalPolicyDecision::Allow
    } else {
        ExternalPolicyDecision::Deny
    }
}

fn failure_code_text(code: Option<FailureCode>) -> String {
    match code {
        Some(FailureCode::PolicyDenied) => "PolicyDenied".to_string(),
        Some(FailureCode::UnboundAgent) => "UnboundAgent".to_string(),
        Some(FailureCode::InvalidArgument) => "InvalidArgument".to_string(),
        None => String::new(),
    }
}

struct EventInput<'a> {
    actor: &'a Actor,
    action_name: &'a str,
    target_resource: &'a str,
    decision: &'a str,
    policy_ref: &'a str,
    input_summary: &'a str,
    effect_summary: &'a str,
    failure_code: &'a str,
    correlation_id: &'a str,
    project_id: &'a str,
}

struct ActionRequestInput<'a> {
    id: &'a str,
    actor: &'a Actor,
    action_name: &'a str,
    project_id: &'a str,
    repository_id: &'a str,
    agent_id: &'a str,
    branch: &'a str,
    status: &'a str,
}

fn redact(value: &str) -> String {
    let lower = value.to_ascii_lowercase();
    if lower.contains("secret") || lower.contains("token") || lower.contains("password") {
        "[redacted-sensitive-input]".to_string()
    } else {
        value.to_string()
    }
}
