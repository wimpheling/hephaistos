use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::{Arc, Mutex};
use time::OffsetDateTime;
use uuid::Uuid;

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
        let conn = self.conn.lock().expect("store mutex poisoned");
        conn.execute_batch(
            r#"
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS identities (
                id TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                display_name TEXT NOT NULL,
                UNIQUE(kind, display_name)
            );

            CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                identity_id TEXT NOT NULL,
                name TEXT NOT NULL UNIQUE,
                FOREIGN KEY(identity_id) REFERENCES identities(id)
            );

            CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                owner_identity_id TEXT NOT NULL,
                FOREIGN KEY(owner_identity_id) REFERENCES identities(id)
            );

            CREATE TABLE IF NOT EXISTS repositories (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                name TEXT NOT NULL,
                path TEXT NOT NULL,
                UNIQUE(project_id, name),
                FOREIGN KEY(project_id) REFERENCES projects(id)
            );

            CREATE TABLE IF NOT EXISTS agents (
                id TEXT PRIMARY KEY,
                identity_id TEXT NOT NULL,
                name TEXT NOT NULL UNIQUE,
                FOREIGN KEY(identity_id) REFERENCES identities(id)
            );

            CREATE TABLE IF NOT EXISTS bindings (
                id TEXT PRIMARY KEY,
                subject_kind TEXT NOT NULL,
                subject_id TEXT NOT NULL,
                relation TEXT NOT NULL,
                object_kind TEXT NOT NULL,
                object_id TEXT NOT NULL,
                revoked INTEGER NOT NULL DEFAULT 0,
                UNIQUE(subject_kind, subject_id, relation, object_kind, object_id)
            );

            CREATE TABLE IF NOT EXISTS policies (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                cedar TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS policy_decisions (
                id TEXT PRIMARY KEY,
                principal_kind TEXT NOT NULL,
                principal_id TEXT NOT NULL,
                action TEXT NOT NULL,
                resource_kind TEXT NOT NULL,
                resource_id TEXT NOT NULL,
                decision TEXT NOT NULL,
                policy_ref TEXT NOT NULL,
                reason TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS action_requests (
                id TEXT PRIMARY KEY,
                created_at TEXT NOT NULL,
                actor_identity_id TEXT NOT NULL,
                action_name TEXT NOT NULL,
                project_id TEXT NOT NULL,
                repository_id TEXT NOT NULL,
                agent_id TEXT NOT NULL,
                branch TEXT NOT NULL,
                status TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS events (
                id TEXT PRIMARY KEY,
                timestamp TEXT NOT NULL,
                actor_identity_id TEXT NOT NULL,
                transport TEXT NOT NULL,
                action_name TEXT NOT NULL,
                target_resource TEXT NOT NULL,
                decision TEXT NOT NULL,
                policy_ref TEXT NOT NULL,
                input_summary TEXT NOT NULL,
                effect_summary TEXT NOT NULL,
                failure_code TEXT NOT NULL,
                correlation_id TEXT NOT NULL,
                project_id TEXT NOT NULL
            );
            "#,
        )?;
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
