use crate::agent_manifest;
use crate::db::{
    ActionRequest, Agent, AgentDefinition, AgentInstance, AgentInstanceResourceAttachment,
    AgentRevision, AgentRun, Binding, Event, Identity, PolicyDecisionRecord, PolicyRecord, Project,
    Repository, ResourceProviderDefinition, ResourceProviderInstance, RuntimeInstance,
    StartAgentResult, Store, User, new_id, now_rfc3339,
};
use crate::policy::{self, PolicyRequest};
use crate::resources::ResourceProvisioner;
use crate::rules::{
    self, ActionKind, AgentStartInput, AuditObligation, EffectPermission, ExternalPolicyDecision,
    FailureCode, IdentityKind, InstanceCreateInput, InstanceDeleteInput, InstanceUpgradeInput,
    ResourceAttachInput, ResourceDeleteInput, ResourceKind, RuleEffect, RuleInput,
    RuntimeActivationInput,
};
use crate::runtime::{HostProcessRuntimeBackend, RuntimeBackend, StubRuntimeBackend};
use anyhow::{Context, bail, ensure};
use std::sync::Arc;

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

#[derive(Debug, Clone)]
pub struct StartAgentOutcome {
    pub runtime: Option<RuntimeInstance>,
    pub run: Option<AgentRun>,
    pub started: bool,
    pub failure_code: String,
}

#[derive(Debug, Clone)]
pub struct DeleteAgentInstanceOutcome {
    pub instance: AgentInstance,
    pub destroyed_resource_instance_ids: Vec<String>,
    pub retained_resource_instance_ids: Vec<String>,
}

#[derive(Clone)]
pub struct Layer1 {
    store: Store,
    runtime: Arc<dyn RuntimeBackend>,
    resources: ResourceProvisioner,
}

impl Layer1 {
    pub fn open(path: impl AsRef<std::path::Path>) -> anyhow::Result<Self> {
        Ok(Self {
            store: Store::open(path)?,
            runtime: Arc::new(HostProcessRuntimeBackend::new(
                std::env::temp_dir().join("hephaistos/runtimes"),
            )),
            resources: ResourceProvisioner::new(std::env::temp_dir().join("hephaistos/resources")),
        })
    }

    pub fn in_memory() -> anyhow::Result<Self> {
        Ok(Self {
            store: Store::in_memory()?,
            runtime: Arc::new(StubRuntimeBackend),
            resources: ResourceProvisioner::new(
                std::env::temp_dir().join(format!("hephaistos-test-resources/{}", new_id())),
            ),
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

    pub fn register_agent_definition(
        &self,
        actor: &Actor,
        project: &str,
        repository: &str,
        source_ref: &str,
        manifest_path: &str,
    ) -> anyhow::Result<(AgentDefinition, AgentRevision)> {
        let project = self.store.project_by_name_or_id(project)?;
        let repository = self
            .store
            .repository_by_name_or_id(&project.id, repository)?;
        let imported = agent_manifest::import(
            std::path::Path::new(&repository.path),
            source_ref,
            manifest_path,
        )?;
        let definition = self.store.get_or_create_agent_definition(
            &repository.id,
            &imported.name,
            manifest_path,
        )?;
        if let Some(revision) = self.store.agent_revision_by_content(
            &definition.id,
            &imported.commit_oid,
            &imported.manifest_blob_oid,
        )? {
            return Ok((definition, revision));
        }
        let revision_id = new_id();
        let retention_ref = format!("refs/hephaistos/agent-revisions/{revision_id}");
        agent_manifest::retain(
            std::path::Path::new(&repository.path),
            &retention_ref,
            &imported.commit_oid,
        )?;
        let revision = AgentRevision {
            id: revision_id,
            agent_definition_id: definition.id.clone(),
            source_ref: imported.source_ref,
            commit_oid: imported.commit_oid,
            manifest_blob_oid: imported.manifest_blob_oid,
            entrypoint: imported.entrypoint,
            runtime_profile: imported.runtime_profile,
            required_resources: imported.required_resources,
            imported_at: now_rfc3339(),
        };
        if let Err(error) = self.store.insert_agent_revision(&revision) {
            agent_manifest::release(std::path::Path::new(&repository.path), &retention_ref)?;
            return Err(error);
        }
        self.record_event(EventInput {
            actor,
            action_name: "agent_revision.import",
            target_resource: &format!("AgentDefinition:{}", definition.name),
            decision: "Succeeded",
            policy_ref: "",
            input_summary: &format!(
                "repository={}, source_ref={}, commit_oid={}",
                repository.name, source_ref, revision.commit_oid
            ),
            effect_summary: "immutable agent revision imported and retained",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok((definition, revision))
    }

    pub fn create_agent_instance(
        &self,
        actor: &Actor,
        project: &str,
        repository: &str,
        agent_definition: &str,
        agent_revision: &str,
        name: &str,
        config_json: &str,
    ) -> anyhow::Result<(AgentInstance, Identity)> {
        ensure!(!name.trim().is_empty(), "agent instance name is required");
        validate_json_object(config_json, "agent instance config")?;
        let project = self.store.project_by_name_or_id(project)?;
        let repository = self
            .store
            .repository_by_name_or_id(&project.id, repository)?;
        let definition = self
            .store
            .agent_definition_by_name_or_id(&repository.id, agent_definition)?;
        let revision = self
            .store
            .agent_revision_by_selector(&definition.id, agent_revision)?;
        let create_decision = rules::decide_instance_create(InstanceCreateInput {
            revision_exists: true,
            revision_is_immutable: is_git_oid(&revision.commit_oid),
            config_is_valid: true,
        });
        ensure_rule_allowed(create_decision)?;
        let (instance, identity) =
            self.store
                .create_agent_instance(&revision.id, &project.id, name, config_json)?;
        self.record_event(EventInput {
            actor,
            action_name: "agent_instance.create",
            target_resource: &format!("AgentInstance:{}", instance.name),
            decision: "Succeeded",
            policy_ref: "",
            input_summary: &format!(
                "definition={}, revision={}, commit_oid={}",
                definition.name, revision.id, revision.commit_oid
            ),
            effect_summary: "agent instance created",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok((instance, identity))
    }

    pub fn register_resource_provider_definition(
        &self,
        actor: &Actor,
        name: &str,
        kind: &str,
        plugin_ref: &str,
        capabilities: &[String],
    ) -> anyhow::Result<ResourceProviderDefinition> {
        ensure!(
            !name.trim().is_empty(),
            "resource provider definition name is required"
        );
        let definition = self.store.register_resource_provider_definition(
            name,
            kind,
            plugin_ref,
            capabilities,
        )?;
        self.record_event(EventInput {
            actor,
            action_name: "resource_provider_definition.register",
            target_resource: &format!("ResourceProviderDefinition:{}", definition.name),
            decision: "Succeeded",
            policy_ref: "",
            input_summary: &format!("kind={}", definition.kind),
            effect_summary: "resource provider definition registered",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: "",
        })?;
        Ok(definition)
    }

    pub fn create_resource_provider_instance(
        &self,
        actor: &Actor,
        project: &str,
        resource_provider_definition: &str,
        name: &str,
        config_json: &str,
        secret_refs: &[String],
        ownership: &str,
        destroy_with_owner: bool,
    ) -> anyhow::Result<ResourceProviderInstance> {
        ensure!(
            !name.trim().is_empty(),
            "resource provider instance name is required"
        );
        validate_json_object(config_json, "resource provider config")?;
        let project = self.store.project_by_name_or_id(project)?;
        let definition = self
            .store
            .resource_provider_definition_by_name_or_id(resource_provider_definition)?;
        ensure!(
            matches!(ownership, "Exclusive" | "Shared"),
            "resource ownership must be Exclusive or Shared"
        );
        ensure!(
            ownership == "Exclusive" || !destroy_with_owner,
            "shared resources cannot be destroyed with one owner"
        );
        let instance_id = new_id();
        let handle_json = self
            .resources
            .provision(&instance_id, &definition.kind, config_json)?;
        let instance = self.store.create_resource_provider_instance(
            &instance_id,
            &definition.id,
            &project.id,
            name,
            config_json,
            secret_refs,
            ownership,
            destroy_with_owner,
            &handle_json,
        );
        let instance = match instance {
            Ok(instance) => instance,
            Err(error) => {
                self.resources
                    .destroy(&handle_json)
                    .context("roll back provisioned resource after metadata failure")?;
                return Err(error);
            }
        };
        self.record_event(EventInput {
            actor,
            action_name: "resource_provider_instance.create",
            target_resource: &format!("ResourceProviderInstance:{}", instance.name),
            decision: "Succeeded",
            policy_ref: "",
            input_summary: &format!(
                "definition={}, secret_refs={}",
                definition.name,
                secret_refs.len()
            ),
            effect_summary: "resource provider instance created",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok(instance)
    }

    pub fn attach_agent_instance_resource(
        &self,
        actor: &Actor,
        project: &str,
        agent_instance: &str,
        resource_provider_instance: &str,
        surface_name: &str,
        capabilities: &[String],
    ) -> anyhow::Result<AgentInstanceResourceAttachment> {
        ensure!(!surface_name.trim().is_empty(), "surface name is required");
        let project = self.store.project_by_name_or_id(project)?;
        let agent_instance = self
            .store
            .agent_instance_by_name_or_id(&project.id, agent_instance)?;
        let provider_instance = self
            .store
            .resource_provider_instance_by_name_or_id(&project.id, resource_provider_instance)?;
        let provider_definition = self.store.resource_provider_definition_by_name_or_id(
            &provider_instance.resource_provider_definition_id,
        )?;
        let revision = self
            .store
            .agent_revision_by_id(&agent_instance.agent_revision_id)?;
        let surface_is_unattached = self
            .store
            .active_resource_attachments(&agent_instance.id)?
            .iter()
            .all(|(attachment, _, _)| attachment.surface_name != surface_name);
        let required = revision
            .required_resources
            .iter()
            .find(|required| required.surface == surface_name);
        let capabilities_allowed = required.is_some_and(|required| {
            required.provider_kind == provider_definition.kind
                && capabilities
                    .iter()
                    .all(|capability| required.capabilities.contains(capability))
                && capabilities
                    .iter()
                    .all(|capability| provider_definition.capabilities.contains(capability))
        });
        let attach_decision = rules::decide_resource_attach(ResourceAttachInput {
            instance_is_active: agent_instance.status == "Active",
            same_project: agent_instance.project_id == provider_instance.project_id,
            provider_is_ready: provider_instance.status == "Ready",
            surface_is_declared: required.is_some(),
            surface_is_unattached,
            capabilities_allowed,
        });
        ensure_rule_allowed(attach_decision)?;
        let attachment = self.store.attach_agent_instance_resource(
            &agent_instance.id,
            &provider_instance.id,
            surface_name,
            capabilities,
        )?;
        self.record_event(EventInput {
            actor,
            action_name: "agent_instance_resource.attach",
            target_resource: &format!(
                "AgentInstance:{}:Surface:{}",
                agent_instance.name, surface_name
            ),
            decision: "Succeeded",
            policy_ref: "",
            input_summary: &format!("provider={}", provider_instance.name),
            effect_summary: "resource provider attached",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok(attachment)
    }

    pub fn delete_resource_provider_instance(
        &self,
        actor: &Actor,
        project: &str,
        resource_provider_instance: &str,
    ) -> anyhow::Result<ResourceProviderInstance> {
        let project = self.store.project_by_name_or_id(project)?;
        let instance = self
            .store
            .resource_provider_instance_by_name_or_id(&project.id, resource_provider_instance)?;
        let active_attachments = self.store.resource_has_active_attachments(&instance.id)?;
        ensure_rule_allowed(rules::decide_resource_delete(ResourceDeleteInput {
            resource_is_active: matches!(instance.status.as_str(), "Ready" | "Retained"),
            active_attachments_exist: active_attachments,
        }))?;
        self.resources.destroy(&instance.handle_json)?;
        self.store
            .update_resource_status(&instance.id, "Destroyed")?;
        let instance = self
            .store
            .resource_provider_instance_by_name_or_id(&project.id, &instance.id)?;
        self.record_event(EventInput {
            actor,
            action_name: "resource_provider_instance.delete",
            target_resource: &format!("ResourceProviderInstance:{}", instance.name),
            decision: "Succeeded",
            policy_ref: "agent-lifecycle-rules",
            input_summary: "active_attachments=0",
            effect_summary: "resource destroyed and metadata tombstoned",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok(instance)
    }

    pub fn start_agent(
        &self,
        actor: &Actor,
        project: &str,
        agent_instance: &str,
    ) -> anyhow::Result<StartAgentOutcome> {
        let project = self.store.project_by_name_or_id(project)?;
        let agent_instance = self
            .store
            .agent_instance_by_name_or_id(&project.id, agent_instance)?;
        let revision = self
            .store
            .agent_revision_by_id(&agent_instance.agent_revision_id)?;
        let definition = self
            .store
            .agent_definition_by_id(&revision.agent_definition_id)?;
        let repository = self.store.repository_by_id(&definition.repository_id)?;
        let attachments = self.store.active_resource_attachments(&agent_instance.id)?;
        let existing = self.store.active_runtime_instance(&agent_instance.id)?;
        let decision = rules::decide_agent_start(AgentStartInput {
            instance_is_active: agent_instance.status == "Active",
            revision_is_available: is_git_oid(&revision.commit_oid),
            requirements_satisfied: requirements_satisfied(&revision, &attachments),
            active_runtime_exists: existing.is_some(),
        });
        debug_assert_eq!(decision.audit_obligation, AuditObligation::Required);
        if decision.effect == RuleEffect::Deny {
            let failure_code = failure_code_text(decision.failure_code);
            self.record_event(EventInput {
                actor,
                action_name: "agent.start",
                target_resource: &format!("AgentInstance:{}", agent_instance.name),
                decision: "Denied",
                policy_ref: "agent-lifecycle-rules",
                input_summary: &format!("agent_instance={}", agent_instance.name),
                effect_summary: "",
                failure_code: &failure_code,
                correlation_id: &new_id(),
                project_id: &project.id,
            })?;
            return Ok(StartAgentOutcome {
                runtime: existing,
                run: None,
                started: false,
                failure_code,
            });
        }

        let runtime_id = new_id();
        let runtime = RuntimeInstance {
            id: runtime_id.clone(),
            agent_instance_id: agent_instance.id.clone(),
            agent_revision_id: revision.id.clone(),
            backend: revision.runtime_profile.clone(),
            workspace_path: String::new(),
            status: "Provisioning".to_string(),
            started_at: now_rfc3339(),
            stopped_at: String::new(),
            failure_reason: String::new(),
        };
        let run = AgentRun {
            id: new_id(),
            runtime_instance_id: runtime_id.clone(),
            agent_instance_id: agent_instance.id.clone(),
            agent_revision_id: revision.id.clone(),
            status: "Starting".to_string(),
            process_id: None,
            started_at: now_rfc3339(),
            finished_at: String::new(),
            exit_code: None,
            failure_reason: String::new(),
        };
        ensure_rule_allowed(rules::decide_runtime_activation(RuntimeActivationInput {
            runtime_revision_matches_instance: runtime.agent_revision_id
                == agent_instance.agent_revision_id,
        }))?;
        match self.store.insert_runtime_and_run(&runtime, &run)? {
            StartAgentResult::AlreadyActive(active) => {
                return Ok(StartAgentOutcome {
                    runtime: Some(active),
                    run: None,
                    started: false,
                    failure_code: "ConcurrentVMExecution".to_string(),
                });
            }
            StartAgentResult::Started(_, _) => {}
        }
        let environment = resource_environment(&attachments);
        let launch = match self.runtime.start(
            &runtime_id,
            std::path::Path::new(&repository.path),
            &revision.commit_oid,
            &revision.entrypoint,
            &revision.runtime_profile,
            &environment,
        ) {
            Ok(launch) => launch,
            Err(error) => {
                self.store
                    .fail_runtime_and_run(&runtime_id, &error.to_string())?;
                return Err(error);
            }
        };
        let (runtime, run) = self.store.activate_runtime_and_run(
            &runtime_id,
            &launch.backend,
            &launch.workspace_path,
            launch.process_id,
        )?;
        self.record_event(EventInput {
            actor,
            action_name: "agent.start",
            target_resource: &format!("AgentInstance:{}", agent_instance.name),
            decision: "Succeeded",
            policy_ref: "agent-lifecycle-rules",
            input_summary: &format!(
                "agent_instance={}, revision={}",
                agent_instance.name, revision.id
            ),
            effect_summary: "runtime provisioned and agent entrypoint launched",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok(StartAgentOutcome {
            runtime: Some(runtime),
            run: Some(run),
            started: true,
            failure_code: String::new(),
        })
    }

    pub fn stop_runtime(
        &self,
        actor: &Actor,
        project: &str,
        runtime_instance: &str,
    ) -> anyhow::Result<(RuntimeInstance, Option<AgentRun>)> {
        let project = self.store.project_by_name_or_id(project)?;
        let runtime = self
            .store
            .runtime_instance_by_id(&project.id, runtime_instance)?;
        ensure!(
            matches!(runtime.status.as_str(), "Provisioning" | "Active"),
            "runtime is not active"
        );
        let run = self.store.active_run_for_runtime(&runtime.id)?;
        self.runtime
            .stop(run.as_ref().and_then(|run| run.process_id))?;
        let (runtime, run) = self.store.stop_runtime(&project.id, &runtime.id)?;
        self.record_event(EventInput {
            actor,
            action_name: "runtime.stop",
            target_resource: &format!("RuntimeInstance:{}", runtime.id),
            decision: "Succeeded",
            policy_ref: "",
            input_summary: &format!("agent_instance_id={}", runtime.agent_instance_id),
            effect_summary: "runtime and active agent run stopped",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok((runtime, run))
    }

    pub fn upgrade_agent_instance(
        &self,
        actor: &Actor,
        project: &str,
        repository: &str,
        agent_instance: &str,
        target_revision: &str,
    ) -> anyhow::Result<(AgentInstance, AgentRevision, AgentRevision)> {
        let project = self.store.project_by_name_or_id(project)?;
        let repository = self
            .store
            .repository_by_name_or_id(&project.id, repository)?;
        let instance = self
            .store
            .agent_instance_by_name_or_id(&project.id, agent_instance)?;
        let previous = self
            .store
            .agent_revision_by_id(&instance.agent_revision_id)?;
        let definition = self
            .store
            .agent_definition_by_id(&previous.agent_definition_id)?;
        ensure!(
            definition.repository_id == repository.id,
            "agent definition does not belong to repository"
        );
        let target = self
            .store
            .agent_revision_by_selector(&definition.id, target_revision)?;
        let active_runtime = self.store.active_runtime_instance(&instance.id)?;
        ensure_rule_allowed(rules::decide_instance_upgrade(InstanceUpgradeInput {
            instance_is_active: instance.status == "Active",
            target_revision_exists: true,
            same_definition: previous.agent_definition_id == target.agent_definition_id,
            active_runtime_exists: active_runtime.is_some(),
        }))?;
        self.store
            .upgrade_agent_instance(&instance.id, &target.id)?;
        let updated = self
            .store
            .agent_instance_by_name_or_id(&project.id, &instance.id)?;
        self.record_event(EventInput {
            actor,
            action_name: "agent_instance.upgrade",
            target_resource: &format!("AgentInstance:{}", instance.name),
            decision: "Succeeded",
            policy_ref: "agent-lifecycle-rules",
            input_summary: &format!("from={}, to={}", previous.id, target.id),
            effect_summary: "agent instance revision pin updated",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok((updated, previous, target))
    }

    pub fn delete_agent_instance(
        &self,
        actor: &Actor,
        project: &str,
        agent_instance: &str,
    ) -> anyhow::Result<DeleteAgentInstanceOutcome> {
        let project = self.store.project_by_name_or_id(project)?;
        let instance = self
            .store
            .agent_instance_by_name_or_id(&project.id, agent_instance)?;
        let active_runtime = self.store.active_runtime_instance(&instance.id)?;
        let attachments = self.store.active_resource_attachments(&instance.id)?;
        let plan = rules::plan_instance_delete(InstanceDeleteInput {
            instance_is_active: instance.status == "Active",
            active_runtime_exists: active_runtime.is_some(),
            active_attachments_exist: !attachments.is_empty(),
        });
        ensure!(
            plan.effect == RuleEffect::Allow,
            "agent instance cannot be deleted"
        );
        self.store.mark_agent_instance_deleting(&instance.id)?;

        if let Some(runtime) = active_runtime {
            let run = self.store.active_run_for_runtime(&runtime.id)?;
            self.runtime
                .stop(run.as_ref().and_then(|run| run.process_id))?;
            self.store.stop_runtime(&project.id, &runtime.id)?;
        }

        let mut destroyed_resource_instance_ids = Vec::new();
        let mut retained_resource_instance_ids = Vec::new();
        for (_, provider, _) in &attachments {
            if provider.ownership == "Exclusive" && provider.destroy_with_owner {
                self.resources.destroy(&provider.handle_json)?;
                self.store
                    .update_resource_status(&provider.id, "Destroyed")?;
                destroyed_resource_instance_ids.push(provider.id.clone());
            } else {
                if provider.ownership == "Exclusive" {
                    self.store
                        .update_resource_status(&provider.id, "Retained")?;
                }
                retained_resource_instance_ids.push(provider.id.clone());
            }
        }
        self.store.detach_agent_instance_resources(&instance.id)?;
        let finalize = rules::decide_delete_finalize(
            self.store.active_runtime_instance(&instance.id)?.is_some(),
            !self
                .store
                .active_resource_attachments(&instance.id)?
                .is_empty(),
        );
        ensure_rule_allowed(finalize)?;
        self.store.finalize_agent_instance_deletion(&instance.id)?;
        let instance = self
            .store
            .agent_instance_by_name_or_id(&project.id, &instance.id)?;
        self.record_event(EventInput {
            actor,
            action_name: "agent_instance.delete",
            target_resource: &format!("AgentInstance:{}", instance.name),
            decision: "Succeeded",
            policy_ref: "agent-lifecycle-rules",
            input_summary: &format!(
                "destroyed_resources={}, retained_resources={}",
                destroyed_resource_instance_ids.len(),
                retained_resource_instance_ids.len()
            ),
            effect_summary: "agent stopped, resources detached, instance tombstoned",
            failure_code: "",
            correlation_id: &new_id(),
            project_id: &project.id,
        })?;
        Ok(DeleteAgentInstanceOutcome {
            instance,
            destroyed_resource_instance_ids,
            retained_resource_instance_ids,
        })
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
        let (object_id, object_label, project_id) = self.resolve_object(object_kind, object)?;
        let (subject_id, subject_label) =
            self.resolve_subject(subject_kind, subject, &project_id)?;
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
        let (agent_id, agent_name) = match self.store.agent_by_name_or_id(agent) {
            Ok(agent) => (agent.id, agent.name),
            Err(_) => {
                let instance = self
                    .store
                    .agent_instance_by_name_or_id(&project.id, agent)?;
                (instance.id, instance.name)
            }
        };
        let target = format!("Repository:{}:{}", repo.name, branch);

        let bound = self.store.has_active_binding(
            "Agent",
            &agent_id,
            "active_for",
            "Project",
            &project.id,
        )?;

        let decision = if bound {
            self.explain_policy(
                "Agent",
                &agent_name,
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
                principal_id: agent_name.clone(),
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
            agent_id: &agent_id,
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
                agent_name, repo.name, branch, message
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

    fn resolve_subject(
        &self,
        kind: &str,
        value: &str,
        project_id: &str,
    ) -> anyhow::Result<(String, String)> {
        match kind {
            "Agent" => match self.store.agent_by_name_or_id(value) {
                Ok(agent) => Ok((agent.id, agent.name)),
                Err(_) => {
                    let instance = self.store.agent_instance_by_name_or_id(project_id, value)?;
                    Ok((instance.id, instance.name))
                }
            },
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
        Some(FailureCode::ConcurrentVMExecution) => "ConcurrentVMExecution".to_string(),
        Some(FailureCode::RevisionNotFound) => "RevisionNotFound".to_string(),
        Some(FailureCode::RevisionNotImmutable) => "RevisionNotImmutable".to_string(),
        Some(FailureCode::InstanceNotActive) => "InstanceNotActive".to_string(),
        Some(FailureCode::MissingRequiredResources) => "MissingRequiredResources".to_string(),
        Some(FailureCode::CapabilityDenied) => "CapabilityDenied".to_string(),
        Some(FailureCode::ResourceScopeMismatch) => "ResourceScopeMismatch".to_string(),
        Some(FailureCode::RuntimeActive) => "RuntimeActive".to_string(),
        Some(FailureCode::DefinitionMismatch) => "DefinitionMismatch".to_string(),
        Some(FailureCode::ResourceInUse) => "ResourceInUse".to_string(),
        Some(FailureCode::ResourceNotActive) => "ResourceNotActive".to_string(),
        Some(FailureCode::RevisionMismatch) => "RevisionMismatch".to_string(),
        None => String::new(),
    }
}

fn ensure_rule_allowed(decision: rules::RuleDecision) -> anyhow::Result<()> {
    ensure!(
        decision.effect == RuleEffect::Allow,
        "lifecycle rule denied operation: {}",
        failure_code_text(decision.failure_code)
    );
    Ok(())
}

fn is_git_oid(value: &str) -> bool {
    matches!(value.len(), 40 | 64) && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn requirements_satisfied(
    revision: &AgentRevision,
    attachments: &[(
        AgentInstanceResourceAttachment,
        ResourceProviderInstance,
        ResourceProviderDefinition,
    )],
) -> bool {
    revision.required_resources.iter().all(|required| {
        attachments
            .iter()
            .any(|(attachment, provider, definition)| {
                attachment.surface_name == required.surface
                    && provider.status == "Ready"
                    && definition.kind == required.provider_kind
                    && required
                        .capabilities
                        .iter()
                        .all(|capability| attachment.capabilities.contains(capability))
            })
    })
}

fn resource_environment(
    attachments: &[(
        AgentInstanceResourceAttachment,
        ResourceProviderInstance,
        ResourceProviderDefinition,
    )],
) -> Vec<(String, String)> {
    attachments
        .iter()
        .map(|(attachment, provider, _)| {
            let surface = attachment
                .surface_name
                .chars()
                .map(|character| {
                    if character.is_ascii_alphanumeric() {
                        character.to_ascii_uppercase()
                    } else {
                        '_'
                    }
                })
                .collect::<String>();
            (
                format!("HEPH_RESOURCE_{surface}"),
                provider.handle_json.clone(),
            )
        })
        .collect()
}

fn validate_json_object(value: &str, label: &str) -> anyhow::Result<()> {
    let parsed: serde_json::Value =
        serde_json::from_str(value).with_context(|| format!("{label} must be valid JSON"))?;
    ensure!(parsed.is_object(), "{label} must be a JSON object");
    Ok(())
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
