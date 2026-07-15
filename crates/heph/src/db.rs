use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::{Arc, Mutex};
use time::OffsetDateTime;
use uuid::Uuid;

const MIGRATIONS: &[(&str, &str)] = &[
    (
        "0001_layer1_core",
        include_str!("../migrations/0001_layer1_core.sql"),
    ),
    (
        "0002_agents_resources_runtime",
        include_str!("../migrations/0002_agents_resources_runtime.sql"),
    ),
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Identity {
    pub id: String,
    pub kind: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct User {
    pub id: String,
    pub identity_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub owner_identity_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Repository {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Agent {
    pub id: String,
    pub identity_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentDefinition {
    pub id: String,
    pub repository_id: String,
    pub name: String,
    pub manifest_path: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RequiredResource {
    pub surface: String,
    pub provider_kind: String,
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentRevision {
    pub id: String,
    pub agent_definition_id: String,
    pub source_ref: String,
    pub commit_oid: String,
    pub manifest_blob_oid: String,
    pub entrypoint: String,
    pub runtime_profile: String,
    pub required_resources: Vec<RequiredResource>,
    pub imported_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentInstance {
    pub id: String,
    pub agent_revision_id: String,
    pub project_id: String,
    pub identity_id: String,
    pub name: String,
    pub config_json: String,
    pub status: String,
    pub created_at: String,
    pub deleted_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResourceProviderDefinition {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub plugin_ref: String,
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResourceProviderInstance {
    pub id: String,
    pub resource_provider_definition_id: String,
    pub project_id: String,
    pub name: String,
    pub config_json: String,
    pub secret_refs: Vec<String>,
    pub ownership: String,
    pub destroy_with_owner: bool,
    pub status: String,
    pub handle_json: String,
    pub created_at: String,
    pub destroyed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentInstanceResourceAttachment {
    pub id: String,
    pub agent_instance_id: String,
    pub resource_provider_instance_id: String,
    pub surface_name: String,
    pub capabilities: Vec<String>,
    pub status: String,
    pub attached_at: String,
    pub detached_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeInstance {
    pub id: String,
    pub agent_instance_id: String,
    pub agent_revision_id: String,
    pub backend: String,
    pub workspace_path: String,
    pub status: String,
    pub started_at: String,
    pub stopped_at: String,
    pub failure_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AgentRun {
    pub id: String,
    pub runtime_instance_id: String,
    pub agent_instance_id: String,
    pub agent_revision_id: String,
    pub status: String,
    pub process_id: Option<u32>,
    pub started_at: String,
    pub finished_at: String,
    pub exit_code: Option<i32>,
    pub failure_reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartAgentResult {
    Started(RuntimeInstance, AgentRun),
    AlreadyActive(RuntimeInstance),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Binding {
    pub id: String,
    pub subject_kind: String,
    pub subject_id: String,
    pub relation: String,
    pub object_kind: String,
    pub object_id: String,
    pub revoked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyRecord {
    pub id: String,
    pub name: String,
    pub cedar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PolicyDecisionRecord {
    pub id: String,
    pub principal_kind: String,
    pub principal_id: String,
    pub action: String,
    pub resource_kind: String,
    pub resource_id: String,
    pub decision: String,
    pub policy_ref: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActionRequest {
    pub id: String,
    pub created_at: String,
    pub actor_identity_id: String,
    pub action_name: String,
    pub project_id: String,
    pub repository_id: String,
    pub agent_id: String,
    pub branch: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub timestamp: String,
    pub actor_identity_id: String,
    pub transport: String,
    pub action_name: String,
    pub target_resource: String,
    pub decision: String,
    pub policy_ref: String,
    pub input_summary: String,
    pub effect_summary: String,
    pub failure_code: String,
    pub correlation_id: String,
    pub project_id: String,
}

#[derive(Clone)]
pub struct Store {
    conn: Arc<Mutex<Connection>>,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let conn = Connection::open(path)?;
        let store = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        store.migrate()?;
        Ok(store)
    }

    pub fn in_memory() -> anyhow::Result<Self> {
        let conn = Connection::open_in_memory()?;
        let store = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> anyhow::Result<()> {
        let mut conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute_batch(
            r#"
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS _heph_migrations (
                name TEXT PRIMARY KEY,
                applied_at TEXT NOT NULL
            );
            "#,
        )?;

        for (name, sql) in MIGRATIONS {
            let applied: Option<String> = conn
                .query_row(
                    "SELECT name FROM _heph_migrations WHERE name = ?1",
                    params![name],
                    |row| row.get(0),
                )
                .optional()?;
            if applied.is_some() {
                continue;
            }

            let tx = conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.execute(
                "INSERT INTO _heph_migrations (name, applied_at) VALUES (?1, ?2)",
                params![name, now_rfc3339()],
            )?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn create_identity(&self, kind: &str, display_name: &str) -> anyhow::Result<Identity> {
        let id = new_id();
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "INSERT INTO identities (id, kind, display_name) VALUES (?1, ?2, ?3)",
            params![id, kind, display_name],
        )?;
        Ok(Identity {
            id,
            kind: kind.to_string(),
            display_name: display_name.to_string(),
        })
    }

    pub fn create_user(&self, name: &str) -> anyhow::Result<(User, Identity)> {
        let identity = self.create_identity("User", name)?;
        let user = User {
            id: new_id(),
            identity_id: identity.id.clone(),
            name: name.to_string(),
        };
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "INSERT INTO users (id, identity_id, name) VALUES (?1, ?2, ?3)",
            params![user.id, user.identity_id, user.name],
        )?;
        Ok((user, identity))
    }

    pub fn create_project(&self, name: &str, owner_identity_id: &str) -> anyhow::Result<Project> {
        let project = Project {
            id: new_id(),
            name: name.to_string(),
            owner_identity_id: owner_identity_id.to_string(),
        };
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "INSERT INTO projects (id, name, owner_identity_id) VALUES (?1, ?2, ?3)",
            params![project.id, project.name, project.owner_identity_id],
        )?;
        Ok(project)
    }

    pub fn register_repository(
        &self,
        project_id: &str,
        name: &str,
        path: &str,
    ) -> anyhow::Result<Repository> {
        let repo = Repository {
            id: new_id(),
            project_id: project_id.to_string(),
            name: name.to_string(),
            path: path.to_string(),
        };
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "INSERT INTO repositories (id, project_id, name, path) VALUES (?1, ?2, ?3, ?4)",
            params![repo.id, repo.project_id, repo.name, repo.path],
        )?;
        Ok(repo)
    }

    pub fn register_agent(&self, name: &str) -> anyhow::Result<(Agent, Identity)> {
        let identity = self.create_identity("Agent", name)?;
        let agent = Agent {
            id: new_id(),
            identity_id: identity.id.clone(),
            name: name.to_string(),
        };
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "INSERT INTO agents (id, identity_id, name) VALUES (?1, ?2, ?3)",
            params![agent.id, agent.identity_id, agent.name],
        )?;
        Ok((agent, identity))
    }

    pub fn get_or_create_agent_definition(
        &self,
        repository_id: &str,
        name: &str,
        manifest_path: &str,
    ) -> anyhow::Result<AgentDefinition> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let existing = conn
            .query_row(
                r#"
                SELECT id, repository_id, name, manifest_path, created_at
                FROM agent_definitions
                WHERE repository_id = ?1 AND name = ?2
                "#,
                params![repository_id, name],
                agent_definition_from_row,
            )
            .optional()?;
        if let Some(definition) = existing {
            anyhow::ensure!(
                definition.manifest_path == manifest_path,
                "agent definition manifest path cannot change"
            );
            return Ok(definition);
        }
        let definition = AgentDefinition {
            id: new_id(),
            repository_id: repository_id.to_string(),
            name: name.to_string(),
            manifest_path: manifest_path.to_string(),
            created_at: now_rfc3339(),
        };
        conn.execute(
            r#"
            INSERT INTO agent_definitions (id, repository_id, name, manifest_path, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5)
            "#,
            params![
                definition.id,
                definition.repository_id,
                definition.name,
                definition.manifest_path,
                definition.created_at,
            ],
        )?;
        Ok(definition)
    }

    pub fn insert_agent_revision(&self, revision: &AgentRevision) -> anyhow::Result<()> {
        let resources_json = serde_json::to_string(&revision.required_resources)?;
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO agent_revisions
                (id, agent_definition_id, source_ref, commit_oid, manifest_blob_oid,
                 entrypoint, runtime_profile, required_resources_json, imported_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
            params![
                revision.id,
                revision.agent_definition_id,
                revision.source_ref,
                revision.commit_oid,
                revision.manifest_blob_oid,
                revision.entrypoint,
                revision.runtime_profile,
                resources_json,
                revision.imported_at,
            ],
        )?;
        Ok(())
    }

    pub fn agent_revision_by_content(
        &self,
        agent_definition_id: &str,
        commit_oid: &str,
        manifest_blob_oid: &str,
    ) -> anyhow::Result<Option<AgentRevision>> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, agent_definition_id, source_ref, commit_oid, manifest_blob_oid,
                   entrypoint, runtime_profile, required_resources_json, imported_at
            FROM agent_revisions
            WHERE agent_definition_id = ?1 AND commit_oid = ?2 AND manifest_blob_oid = ?3
            "#,
            params![agent_definition_id, commit_oid, manifest_blob_oid],
            agent_revision_from_row,
        )
        .optional()
        .map_err(Into::into)
    }

    pub fn create_agent_instance(
        &self,
        agent_revision_id: &str,
        project_id: &str,
        name: &str,
        config_json: &str,
    ) -> anyhow::Result<(AgentInstance, Identity)> {
        let instance_id = new_id();
        let identity = Identity {
            id: new_id(),
            kind: "Agent".to_string(),
            display_name: format!("{project_id}/{name}"),
        };
        let instance = AgentInstance {
            id: instance_id,
            agent_revision_id: agent_revision_id.to_string(),
            project_id: project_id.to_string(),
            identity_id: identity.id.clone(),
            name: name.to_string(),
            config_json: config_json.to_string(),
            status: "Active".to_string(),
            created_at: now_rfc3339(),
            deleted_at: String::new(),
        };
        let mut conn = self.conn.lock().expect("store mutex poisoned");
        let tx = conn.transaction()?;
        tx.execute(
            "INSERT INTO identities (id, kind, display_name) VALUES (?1, ?2, ?3)",
            params![identity.id, identity.kind, identity.display_name],
        )?;
        tx.execute(
            r#"
            INSERT INTO agent_instances
                (id, agent_revision_id, project_id, identity_id, name, config_json,
                 status, created_at, deleted_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
            params![
                instance.id,
                instance.agent_revision_id,
                instance.project_id,
                instance.identity_id,
                instance.name,
                instance.config_json,
                instance.status,
                instance.created_at,
                instance.deleted_at,
            ],
        )?;
        tx.commit()?;
        Ok((instance, identity))
    }

    pub fn register_resource_provider_definition(
        &self,
        name: &str,
        kind: &str,
        plugin_ref: &str,
        capabilities: &[String],
    ) -> anyhow::Result<ResourceProviderDefinition> {
        let definition = ResourceProviderDefinition {
            id: new_id(),
            name: name.to_string(),
            kind: kind.to_string(),
            plugin_ref: plugin_ref.to_string(),
            capabilities: capabilities.to_vec(),
        };
        let capabilities_json = serde_json::to_string(capabilities)?;
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO resource_provider_definitions
                (id, name, kind, plugin_ref, capabilities_json)
            VALUES (?1, ?2, ?3, ?4, ?5)
            "#,
            params![
                definition.id,
                definition.name,
                definition.kind,
                definition.plugin_ref,
                capabilities_json,
            ],
        )?;
        Ok(definition)
    }

    pub fn create_resource_provider_instance(
        &self,
        id: &str,
        resource_provider_definition_id: &str,
        project_id: &str,
        name: &str,
        config_json: &str,
        secret_refs: &[String],
        ownership: &str,
        destroy_with_owner: bool,
        handle_json: &str,
    ) -> anyhow::Result<ResourceProviderInstance> {
        let instance = ResourceProviderInstance {
            id: id.to_string(),
            resource_provider_definition_id: resource_provider_definition_id.to_string(),
            project_id: project_id.to_string(),
            name: name.to_string(),
            config_json: config_json.to_string(),
            secret_refs: secret_refs.to_vec(),
            ownership: ownership.to_string(),
            destroy_with_owner,
            status: "Ready".to_string(),
            handle_json: handle_json.to_string(),
            created_at: now_rfc3339(),
            destroyed_at: String::new(),
        };
        let secret_refs_json = serde_json::to_string(&instance.secret_refs)?;
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO resource_provider_instances
                (id, resource_provider_definition_id, project_id, name, config_json,
                 secret_refs_json, ownership, destroy_with_owner, status, handle_json,
                 created_at, destroyed_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            "#,
            params![
                instance.id,
                instance.resource_provider_definition_id,
                instance.project_id,
                instance.name,
                instance.config_json,
                secret_refs_json,
                instance.ownership,
                i64::from(instance.destroy_with_owner),
                instance.status,
                instance.handle_json,
                instance.created_at,
                instance.destroyed_at,
            ],
        )?;
        Ok(instance)
    }

    pub fn attach_agent_instance_resource(
        &self,
        agent_instance_id: &str,
        resource_provider_instance_id: &str,
        surface_name: &str,
        capabilities: &[String],
    ) -> anyhow::Result<AgentInstanceResourceAttachment> {
        let attachment = AgentInstanceResourceAttachment {
            id: new_id(),
            agent_instance_id: agent_instance_id.to_string(),
            resource_provider_instance_id: resource_provider_instance_id.to_string(),
            surface_name: surface_name.to_string(),
            capabilities: capabilities.to_vec(),
            status: "Attached".to_string(),
            attached_at: now_rfc3339(),
            detached_at: String::new(),
        };
        let capabilities_json = serde_json::to_string(&attachment.capabilities)?;
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO agent_instance_resource_attachments
                (id, agent_instance_id, resource_provider_instance_id, surface_name,
                 capabilities_json, status, attached_at, detached_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
            params![
                attachment.id,
                attachment.agent_instance_id,
                attachment.resource_provider_instance_id,
                attachment.surface_name,
                capabilities_json,
                attachment.status,
                attachment.attached_at,
                attachment.detached_at,
            ],
        )?;
        Ok(attachment)
    }

    pub fn insert_runtime_and_run(
        &self,
        runtime: &RuntimeInstance,
        run: &AgentRun,
    ) -> anyhow::Result<StartAgentResult> {
        let mut conn = self.conn.lock().expect("store mutex poisoned");
        let tx = conn.transaction()?;
        let active = tx
            .query_row(
                r#"
                SELECT id, agent_instance_id, agent_revision_id, backend, workspace_path,
                       status, started_at, stopped_at, failure_reason
                FROM runtime_instances
                WHERE agent_instance_id = ?1 AND status IN ('Provisioning', 'Active')
                "#,
                params![runtime.agent_instance_id],
                runtime_instance_from_row,
            )
            .optional()?;
        if let Some(runtime) = active {
            return Ok(StartAgentResult::AlreadyActive(runtime));
        }
        tx.execute(
            r#"
            INSERT INTO runtime_instances
                (id, agent_instance_id, agent_revision_id, backend, workspace_path,
                 status, started_at, stopped_at, failure_reason)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
            params![
                runtime.id,
                runtime.agent_instance_id,
                runtime.agent_revision_id,
                runtime.backend,
                runtime.workspace_path,
                runtime.status,
                runtime.started_at,
                runtime.stopped_at,
                runtime.failure_reason,
            ],
        )?;
        tx.execute(
            r#"
            INSERT INTO agent_runs
                (id, runtime_instance_id, agent_instance_id, agent_revision_id, status,
                 process_id, started_at, finished_at, exit_code, failure_reason)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
            "#,
            params![
                run.id,
                run.runtime_instance_id,
                run.agent_instance_id,
                run.agent_revision_id,
                run.status,
                run.process_id,
                run.started_at,
                run.finished_at,
                run.exit_code,
                run.failure_reason,
            ],
        )?;
        tx.commit()?;
        Ok(StartAgentResult::Started(runtime.clone(), run.clone()))
    }

    pub fn stop_runtime(
        &self,
        project_id: &str,
        runtime_id: &str,
    ) -> anyhow::Result<(RuntimeInstance, Option<AgentRun>)> {
        let stopped_at = now_rfc3339();
        let mut conn = self.conn.lock().expect("store mutex poisoned");
        let tx = conn.transaction()?;
        tx.execute(
            r#"
            UPDATE runtime_instances
            SET status = 'Stopped', stopped_at = ?1
            WHERE id = ?2
              AND agent_instance_id IN (
                  SELECT id FROM agent_instances WHERE project_id = ?3
              )
              AND status = 'Active'
            "#,
            params![stopped_at, runtime_id, project_id],
        )?;
        tx.execute(
            r#"
            UPDATE agent_runs
            SET status = 'Stopped', finished_at = ?1
            WHERE runtime_instance_id = ?2 AND status IN ('Starting', 'Running')
            "#,
            params![stopped_at, runtime_id],
        )?;
        let runtime = tx.query_row(
            r#"
            SELECT runtime.id, runtime.agent_instance_id, runtime.agent_revision_id,
                   runtime.backend, runtime.workspace_path, runtime.status,
                   runtime.started_at, runtime.stopped_at, runtime.failure_reason
            FROM runtime_instances runtime
            JOIN agent_instances ai ON ai.id = runtime.agent_instance_id
            WHERE runtime.id = ?1 AND ai.project_id = ?2
            "#,
            params![runtime_id, project_id],
            runtime_instance_from_row,
        )?;
        let run = tx
            .query_row(
                r#"
                SELECT id, runtime_instance_id, agent_instance_id, agent_revision_id,
                       status, process_id, started_at, finished_at, exit_code, failure_reason
                FROM agent_runs WHERE runtime_instance_id = ?1 ORDER BY started_at DESC LIMIT 1
                "#,
                params![runtime_id],
                agent_run_from_row,
            )
            .optional()?;
        tx.commit()?;
        Ok((runtime, run))
    }

    pub fn activate_runtime_and_run(
        &self,
        runtime_id: &str,
        backend: &str,
        workspace_path: &str,
        process_id: Option<u32>,
    ) -> anyhow::Result<(RuntimeInstance, AgentRun)> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            r#"
            UPDATE runtime_instances
            SET backend = ?1, workspace_path = ?2, status = 'Active'
            WHERE id = ?3 AND status = 'Provisioning'
            "#,
            params![backend, workspace_path, runtime_id],
        )?;
        conn.execute(
            r#"
            UPDATE agent_runs SET status = 'Running', process_id = ?1
            WHERE runtime_instance_id = ?2 AND status = 'Starting'
            "#,
            params![process_id, runtime_id],
        )?;
        let runtime = conn.query_row(
            r#"
            SELECT id, agent_instance_id, agent_revision_id, backend, workspace_path,
                   status, started_at, stopped_at, failure_reason
            FROM runtime_instances WHERE id = ?1
            "#,
            params![runtime_id],
            runtime_instance_from_row,
        )?;
        let run = conn.query_row(
            r#"
            SELECT id, runtime_instance_id, agent_instance_id, agent_revision_id,
                   status, process_id, started_at, finished_at, exit_code, failure_reason
            FROM agent_runs WHERE runtime_instance_id = ?1
            "#,
            params![runtime_id],
            agent_run_from_row,
        )?;
        Ok((runtime, run))
    }

    pub fn fail_runtime_and_run(&self, runtime_id: &str, reason: &str) -> anyhow::Result<()> {
        let timestamp = now_rfc3339();
        let mut conn = self.conn.lock().expect("store mutex poisoned");
        let tx = conn.transaction()?;
        tx.execute(
            r#"
            UPDATE runtime_instances
            SET status = 'Failed', stopped_at = ?1, failure_reason = ?2
            WHERE id = ?3
            "#,
            params![timestamp, reason, runtime_id],
        )?;
        tx.execute(
            r#"
            UPDATE agent_runs
            SET status = 'Failed', finished_at = ?1, failure_reason = ?2
            WHERE runtime_instance_id = ?3
            "#,
            params![timestamp, reason, runtime_id],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn create_binding(
        &self,
        subject_kind: &str,
        subject_id: &str,
        relation: &str,
        object_kind: &str,
        object_id: &str,
    ) -> anyhow::Result<Binding> {
        let binding = Binding {
            id: new_id(),
            subject_kind: subject_kind.to_string(),
            subject_id: subject_id.to_string(),
            relation: relation.to_string(),
            object_kind: object_kind.to_string(),
            object_id: object_id.to_string(),
            revoked: false,
        };
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO bindings
                (id, subject_kind, subject_id, relation, object_kind, object_id, revoked)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)
            "#,
            params![
                binding.id,
                binding.subject_kind,
                binding.subject_id,
                binding.relation,
                binding.object_kind,
                binding.object_id
            ],
        )?;
        Ok(binding)
    }

    pub fn attach_policy(&self, name: &str, cedar: &str) -> anyhow::Result<PolicyRecord> {
        let policy = PolicyRecord {
            id: new_id(),
            name: name.to_string(),
            cedar: cedar.to_string(),
        };
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "INSERT INTO policies (id, name, cedar) VALUES (?1, ?2, ?3)",
            params![policy.id, policy.name, policy.cedar],
        )?;
        Ok(policy)
    }

    pub fn policies(&self) -> anyhow::Result<Vec<PolicyRecord>> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let mut stmt = conn.prepare("SELECT id, name, cedar FROM policies ORDER BY name")?;
        rows(stmt.query_map([], |row| {
            Ok(PolicyRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                cedar: row.get(2)?,
            })
        })?)
    }

    pub fn insert_policy_decision(&self, decision: &PolicyDecisionRecord) -> anyhow::Result<()> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO policy_decisions
                (id, principal_kind, principal_id, action, resource_kind, resource_id, decision, policy_ref, reason)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
            params![
                decision.id,
                decision.principal_kind,
                decision.principal_id,
                decision.action,
                decision.resource_kind,
                decision.resource_id,
                decision.decision,
                decision.policy_ref,
                decision.reason,
            ],
        )?;
        Ok(())
    }

    pub fn insert_action_request(&self, request: &ActionRequest) -> anyhow::Result<()> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO action_requests
                (id, created_at, actor_identity_id, action_name, project_id, repository_id, agent_id, branch, status)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
            params![
                request.id,
                request.created_at,
                request.actor_identity_id,
                request.action_name,
                request.project_id,
                request.repository_id,
                request.agent_id,
                request.branch,
                request.status,
            ],
        )?;
        Ok(())
    }

    pub fn insert_event(&self, event: &Event) -> anyhow::Result<()> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            r#"
            INSERT INTO events
                (id, timestamp, actor_identity_id, transport, action_name, target_resource, decision, policy_ref, input_summary, effect_summary, failure_code, correlation_id, project_id)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
            "#,
            params![
                event.id,
                event.timestamp,
                event.actor_identity_id,
                event.transport,
                event.action_name,
                event.target_resource,
                event.decision,
                event.policy_ref,
                event.input_summary,
                event.effect_summary,
                event.failure_code,
                event.correlation_id,
                event.project_id,
            ],
        )?;
        Ok(())
    }

    pub fn events_for_project(&self, project_id: &str) -> anyhow::Result<Vec<Event>> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let mut stmt = conn.prepare(
            r#"
            SELECT id, timestamp, actor_identity_id, transport, action_name, target_resource,
                   decision, policy_ref, input_summary, effect_summary, failure_code, correlation_id, project_id
            FROM events
            WHERE project_id = ?1 OR ?1 = ''
            ORDER BY timestamp, id
            "#,
        )?;
        rows(stmt.query_map(params![project_id], event_from_row)?)
    }

    pub fn identity_by_display_name(&self, kind: &str, name: &str) -> anyhow::Result<Identity> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            "SELECT id, kind, display_name FROM identities WHERE kind = ?1 AND display_name = ?2",
            params![kind, name],
            |row| {
                Ok(Identity {
                    id: row.get(0)?,
                    kind: row.get(1)?,
                    display_name: row.get(2)?,
                })
            },
        )
        .map_err(Into::into)
    }

    pub fn user_by_name(&self, name: &str) -> anyhow::Result<User> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            "SELECT id, identity_id, name FROM users WHERE name = ?1",
            params![name],
            |row| {
                Ok(User {
                    id: row.get(0)?,
                    identity_id: row.get(1)?,
                    name: row.get(2)?,
                })
            },
        )
        .map_err(Into::into)
    }

    pub fn project_by_name_or_id(&self, value: &str) -> anyhow::Result<Project> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            "SELECT id, name, owner_identity_id FROM projects WHERE id = ?1 OR name = ?1",
            params![value],
            |row| {
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    owner_identity_id: row.get(2)?,
                })
            },
        )
        .map_err(Into::into)
    }

    pub fn repository_by_name_or_id(
        &self,
        project_id: &str,
        value: &str,
    ) -> anyhow::Result<Repository> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, project_id, name, path
            FROM repositories
            WHERE project_id = ?1 AND (id = ?2 OR name = ?2)
            "#,
            params![project_id, value],
            |row| {
                Ok(Repository {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    name: row.get(2)?,
                    path: row.get(3)?,
                })
            },
        )
        .map_err(Into::into)
    }

    pub fn repository_by_id(&self, id: &str) -> anyhow::Result<Repository> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            "SELECT id, project_id, name, path FROM repositories WHERE id = ?1",
            params![id],
            |row| {
                Ok(Repository {
                    id: row.get(0)?,
                    project_id: row.get(1)?,
                    name: row.get(2)?,
                    path: row.get(3)?,
                })
            },
        )
        .map_err(Into::into)
    }

    pub fn agent_by_name_or_id(&self, value: &str) -> anyhow::Result<Agent> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            "SELECT id, identity_id, name FROM agents WHERE id = ?1 OR name = ?1",
            params![value],
            |row| {
                Ok(Agent {
                    id: row.get(0)?,
                    identity_id: row.get(1)?,
                    name: row.get(2)?,
                })
            },
        )
        .map_err(Into::into)
    }

    pub fn agent_definition_by_name_or_id(
        &self,
        repository_id: &str,
        value: &str,
    ) -> anyhow::Result<AgentDefinition> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, repository_id, name, manifest_path, created_at
            FROM agent_definitions
            WHERE repository_id = ?1 AND (id = ?2 OR name = ?2)
            "#,
            params![repository_id, value],
            agent_definition_from_row,
        )
        .map_err(Into::into)
    }

    pub fn agent_revision_by_selector(
        &self,
        agent_definition_id: &str,
        value: &str,
    ) -> anyhow::Result<AgentRevision> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, agent_definition_id, source_ref, commit_oid, manifest_blob_oid,
                   entrypoint, runtime_profile, required_resources_json, imported_at
            FROM agent_revisions
            WHERE agent_definition_id = ?1
              AND (id = ?2 OR commit_oid = ?2 OR source_ref = ?2)
            ORDER BY imported_at DESC
            LIMIT 1
            "#,
            params![agent_definition_id, value],
            agent_revision_from_row,
        )
        .map_err(Into::into)
    }

    pub fn agent_revision_by_id(&self, id: &str) -> anyhow::Result<AgentRevision> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, agent_definition_id, source_ref, commit_oid, manifest_blob_oid,
                   entrypoint, runtime_profile, required_resources_json, imported_at
            FROM agent_revisions WHERE id = ?1
            "#,
            params![id],
            agent_revision_from_row,
        )
        .map_err(Into::into)
    }

    pub fn agent_definition_by_id(&self, id: &str) -> anyhow::Result<AgentDefinition> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, repository_id, name, manifest_path, created_at
            FROM agent_definitions WHERE id = ?1
            "#,
            params![id],
            agent_definition_from_row,
        )
        .map_err(Into::into)
    }

    pub fn agent_instance_by_name_or_id(
        &self,
        project_id: &str,
        value: &str,
    ) -> anyhow::Result<AgentInstance> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, agent_revision_id, project_id, identity_id, name, config_json,
                   status, created_at, deleted_at
            FROM agent_instances
            WHERE project_id = ?1 AND (id = ?2 OR name = ?2)
            "#,
            params![project_id, value],
            |row| {
                Ok(AgentInstance {
                    id: row.get(0)?,
                    agent_revision_id: row.get(1)?,
                    project_id: row.get(2)?,
                    identity_id: row.get(3)?,
                    name: row.get(4)?,
                    config_json: row.get(5)?,
                    status: row.get(6)?,
                    created_at: row.get(7)?,
                    deleted_at: row.get(8)?,
                })
            },
        )
        .map_err(Into::into)
    }

    pub fn resource_provider_definition_by_name_or_id(
        &self,
        value: &str,
    ) -> anyhow::Result<ResourceProviderDefinition> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, name, kind, plugin_ref, capabilities_json
            FROM resource_provider_definitions
            WHERE id = ?1 OR name = ?1
            "#,
            params![value],
            |row| {
                Ok(ResourceProviderDefinition {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    kind: row.get(2)?,
                    plugin_ref: row.get(3)?,
                    capabilities: json_from_row(row, 4)?,
                })
            },
        )
        .map_err(Into::into)
    }

    pub fn resource_provider_instance_by_name_or_id(
        &self,
        project_id: &str,
        value: &str,
    ) -> anyhow::Result<ResourceProviderInstance> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, resource_provider_definition_id, project_id, name, config_json,
                   secret_refs_json, ownership, destroy_with_owner, status, handle_json,
                   created_at, destroyed_at
            FROM resource_provider_instances
            WHERE project_id = ?1 AND (id = ?2 OR name = ?2)
            "#,
            params![project_id, value],
            |row| {
                Ok(ResourceProviderInstance {
                    id: row.get(0)?,
                    resource_provider_definition_id: row.get(1)?,
                    project_id: row.get(2)?,
                    name: row.get(3)?,
                    config_json: row.get(4)?,
                    secret_refs: json_vec_from_row(row, 5)?,
                    ownership: row.get(6)?,
                    destroy_with_owner: row.get::<_, i64>(7)? != 0,
                    status: row.get(8)?,
                    handle_json: row.get(9)?,
                    created_at: row.get(10)?,
                    destroyed_at: row.get(11)?,
                })
            },
        )
        .map_err(Into::into)
    }

    pub fn active_runtime_instance(
        &self,
        agent_instance_id: &str,
    ) -> anyhow::Result<Option<RuntimeInstance>> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, agent_instance_id, agent_revision_id, backend, workspace_path,
                   status, started_at, stopped_at, failure_reason
            FROM runtime_instances
            WHERE agent_instance_id = ?1 AND status IN ('Provisioning', 'Active')
            "#,
            params![agent_instance_id],
            runtime_instance_from_row,
        )
        .optional()
        .map_err(Into::into)
    }

    pub fn runtime_instance_by_id(
        &self,
        project_id: &str,
        runtime_id: &str,
    ) -> anyhow::Result<RuntimeInstance> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT runtime.id, runtime.agent_instance_id, runtime.agent_revision_id,
                   runtime.backend, runtime.workspace_path, runtime.status,
                   runtime.started_at, runtime.stopped_at, runtime.failure_reason
            FROM runtime_instances runtime
            JOIN agent_instances ai ON ai.id = runtime.agent_instance_id
            WHERE runtime.id = ?1 AND ai.project_id = ?2
            "#,
            params![runtime_id, project_id],
            runtime_instance_from_row,
        )
        .map_err(Into::into)
    }

    pub fn active_run_for_runtime(&self, runtime_id: &str) -> anyhow::Result<Option<AgentRun>> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.query_row(
            r#"
            SELECT id, runtime_instance_id, agent_instance_id, agent_revision_id,
                   status, process_id, started_at, finished_at, exit_code, failure_reason
            FROM agent_runs
            WHERE runtime_instance_id = ?1 AND status IN ('Starting', 'Running')
            LIMIT 1
            "#,
            params![runtime_id],
            agent_run_from_row,
        )
        .optional()
        .map_err(Into::into)
    }

    pub fn active_resource_attachments(
        &self,
        agent_instance_id: &str,
    ) -> anyhow::Result<
        Vec<(
            AgentInstanceResourceAttachment,
            ResourceProviderInstance,
            ResourceProviderDefinition,
        )>,
    > {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let mut stmt = conn.prepare(
            r#"
            SELECT a.id, a.agent_instance_id, a.resource_provider_instance_id,
                   a.surface_name, a.capabilities_json, a.status, a.attached_at, a.detached_at,
                   i.id, i.resource_provider_definition_id, i.project_id, i.name,
                   i.config_json, i.secret_refs_json, i.ownership, i.destroy_with_owner,
                   i.status, i.handle_json, i.created_at, i.destroyed_at,
                   d.id, d.name, d.kind, d.plugin_ref, d.capabilities_json
            FROM agent_instance_resource_attachments a
            JOIN resource_provider_instances i ON i.id = a.resource_provider_instance_id
            JOIN resource_provider_definitions d ON d.id = i.resource_provider_definition_id
            WHERE a.agent_instance_id = ?1 AND a.status = 'Attached'
            ORDER BY a.surface_name
            "#,
        )?;
        rows(stmt.query_map(params![agent_instance_id], |row| {
            Ok((
                AgentInstanceResourceAttachment {
                    id: row.get(0)?,
                    agent_instance_id: row.get(1)?,
                    resource_provider_instance_id: row.get(2)?,
                    surface_name: row.get(3)?,
                    capabilities: json_from_row(row, 4)?,
                    status: row.get(5)?,
                    attached_at: row.get(6)?,
                    detached_at: row.get(7)?,
                },
                ResourceProviderInstance {
                    id: row.get(8)?,
                    resource_provider_definition_id: row.get(9)?,
                    project_id: row.get(10)?,
                    name: row.get(11)?,
                    config_json: row.get(12)?,
                    secret_refs: json_from_row(row, 13)?,
                    ownership: row.get(14)?,
                    destroy_with_owner: row.get::<_, i64>(15)? != 0,
                    status: row.get(16)?,
                    handle_json: row.get(17)?,
                    created_at: row.get(18)?,
                    destroyed_at: row.get(19)?,
                },
                ResourceProviderDefinition {
                    id: row.get(20)?,
                    name: row.get(21)?,
                    kind: row.get(22)?,
                    plugin_ref: row.get(23)?,
                    capabilities: json_from_row(row, 24)?,
                },
            ))
        })?)
    }

    pub fn resource_has_active_attachments(
        &self,
        resource_provider_instance_id: &str,
    ) -> anyhow::Result<bool> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let exists = conn
            .query_row(
                r#"
                SELECT 1
                FROM agent_instance_resource_attachments
                WHERE resource_provider_instance_id = ?1 AND status = 'Attached'
                LIMIT 1
                "#,
                params![resource_provider_instance_id],
                |row| row.get::<_, i64>(0),
            )
            .optional()?;
        Ok(exists.is_some())
    }

    pub fn upgrade_agent_instance(
        &self,
        instance_id: &str,
        target_revision_id: &str,
    ) -> anyhow::Result<()> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "UPDATE agent_instances SET agent_revision_id = ?1 WHERE id = ?2 AND status = 'Active'",
            params![target_revision_id, instance_id],
        )?;
        Ok(())
    }

    pub fn mark_agent_instance_deleting(&self, instance_id: &str) -> anyhow::Result<()> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "UPDATE agent_instances SET status = 'Deleting' WHERE id = ?1 AND status = 'Active'",
            params![instance_id],
        )?;
        Ok(())
    }

    pub fn detach_agent_instance_resources(&self, instance_id: &str) -> anyhow::Result<()> {
        let timestamp = now_rfc3339();
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            r#"
            UPDATE agent_instance_resource_attachments
            SET status = 'Detached', detached_at = ?1
            WHERE agent_instance_id = ?2 AND status = 'Attached'
            "#,
            params![timestamp, instance_id],
        )?;
        Ok(())
    }

    pub fn finalize_agent_instance_deletion(&self, instance_id: &str) -> anyhow::Result<()> {
        let timestamp = now_rfc3339();
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "UPDATE agent_instances SET status = 'Deleted', deleted_at = ?1 WHERE id = ?2 AND status = 'Deleting'",
            params![timestamp, instance_id],
        )?;
        Ok(())
    }

    pub fn update_resource_status(&self, id: &str, status: &str) -> anyhow::Result<()> {
        let destroyed_at = if status == "Destroyed" {
            now_rfc3339()
        } else {
            String::new()
        };
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute(
            "UPDATE resource_provider_instances SET status = ?1, destroyed_at = ?2 WHERE id = ?3",
            params![status, destroyed_at, id],
        )?;
        Ok(())
    }

    pub fn has_active_binding(
        &self,
        subject_kind: &str,
        subject_id: &str,
        relation: &str,
        object_kind: &str,
        object_id: &str,
    ) -> anyhow::Result<bool> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let exists: Option<i64> = conn
            .query_row(
                r#"
                SELECT 1 FROM bindings
                WHERE subject_kind = ?1 AND subject_id = ?2 AND relation = ?3
                  AND object_kind = ?4 AND object_id = ?5 AND revoked = 0
                LIMIT 1
                "#,
                params![subject_kind, subject_id, relation, object_kind, object_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(exists.is_some())
    }
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .expect("format timestamp")
}

fn rows<T>(rows: impl Iterator<Item = rusqlite::Result<T>>) -> anyhow::Result<Vec<T>> {
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(Into::into)
}

fn event_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Event> {
    Ok(Event {
        id: row.get(0)?,
        timestamp: row.get(1)?,
        actor_identity_id: row.get(2)?,
        transport: row.get(3)?,
        action_name: row.get(4)?,
        target_resource: row.get(5)?,
        decision: row.get(6)?,
        policy_ref: row.get(7)?,
        input_summary: row.get(8)?,
        effect_summary: row.get(9)?,
        failure_code: row.get(10)?,
        correlation_id: row.get(11)?,
        project_id: row.get(12)?,
    })
}

fn agent_definition_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<AgentDefinition> {
    Ok(AgentDefinition {
        id: row.get(0)?,
        repository_id: row.get(1)?,
        name: row.get(2)?,
        manifest_path: row.get(3)?,
        created_at: row.get(4)?,
    })
}

fn agent_revision_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<AgentRevision> {
    Ok(AgentRevision {
        id: row.get(0)?,
        agent_definition_id: row.get(1)?,
        source_ref: row.get(2)?,
        commit_oid: row.get(3)?,
        manifest_blob_oid: row.get(4)?,
        entrypoint: row.get(5)?,
        runtime_profile: row.get(6)?,
        required_resources: json_from_row(row, 7)?,
        imported_at: row.get(8)?,
    })
}

fn runtime_instance_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RuntimeInstance> {
    Ok(RuntimeInstance {
        id: row.get(0)?,
        agent_instance_id: row.get(1)?,
        agent_revision_id: row.get(2)?,
        backend: row.get(3)?,
        workspace_path: row.get(4)?,
        status: row.get(5)?,
        started_at: row.get(6)?,
        stopped_at: row.get(7)?,
        failure_reason: row.get(8)?,
    })
}

fn agent_run_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<AgentRun> {
    Ok(AgentRun {
        id: row.get(0)?,
        runtime_instance_id: row.get(1)?,
        agent_instance_id: row.get(2)?,
        agent_revision_id: row.get(3)?,
        status: row.get(4)?,
        process_id: row.get(5)?,
        started_at: row.get(6)?,
        finished_at: row.get(7)?,
        exit_code: row.get(8)?,
        failure_reason: row.get(9)?,
    })
}

fn json_vec_from_row(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Vec<String>> {
    json_from_row(row, index)
}

fn json_from_row<T: serde::de::DeserializeOwned>(
    row: &rusqlite::Row<'_>,
    index: usize,
) -> rusqlite::Result<T> {
    let json: String = row.get(index)?;
    serde_json::from_str(&json).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })
}
