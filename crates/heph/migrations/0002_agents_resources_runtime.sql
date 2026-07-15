CREATE TABLE agent_definitions (
    id TEXT PRIMARY KEY,
    repository_id TEXT NOT NULL,
    name TEXT NOT NULL,
    manifest_path TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE(repository_id, name),
    FOREIGN KEY(repository_id) REFERENCES repositories(id)
);

CREATE TABLE agent_revisions (
    id TEXT PRIMARY KEY,
    agent_definition_id TEXT NOT NULL,
    source_ref TEXT NOT NULL,
    commit_oid TEXT NOT NULL,
    manifest_blob_oid TEXT NOT NULL,
    entrypoint TEXT NOT NULL,
    runtime_profile TEXT NOT NULL,
    required_resources_json TEXT NOT NULL,
    imported_at TEXT NOT NULL,
    UNIQUE(agent_definition_id, commit_oid, manifest_blob_oid),
    FOREIGN KEY(agent_definition_id) REFERENCES agent_definitions(id)
);

CREATE TABLE agent_instances (
    id TEXT PRIMARY KEY,
    agent_revision_id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    identity_id TEXT NOT NULL,
    name TEXT NOT NULL,
    config_json TEXT NOT NULL,
    status TEXT NOT NULL CHECK(status IN ('Active', 'Deleting', 'Deleted')),
    created_at TEXT NOT NULL,
    deleted_at TEXT NOT NULL,
    UNIQUE(project_id, name),
    FOREIGN KEY(agent_revision_id) REFERENCES agent_revisions(id),
    FOREIGN KEY(project_id) REFERENCES projects(id),
    FOREIGN KEY(identity_id) REFERENCES identities(id)
);

CREATE TABLE resource_provider_definitions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    kind TEXT NOT NULL,
    plugin_ref TEXT NOT NULL,
    capabilities_json TEXT NOT NULL
);

CREATE TABLE resource_provider_instances (
    id TEXT PRIMARY KEY,
    resource_provider_definition_id TEXT NOT NULL,
    project_id TEXT NOT NULL,
    name TEXT NOT NULL,
    config_json TEXT NOT NULL,
    secret_refs_json TEXT NOT NULL,
    ownership TEXT NOT NULL CHECK(ownership IN ('Exclusive', 'Shared')),
    destroy_with_owner INTEGER NOT NULL,
    status TEXT NOT NULL CHECK(status IN ('Ready', 'Retained', 'Destroyed', 'Failed')),
    handle_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    destroyed_at TEXT NOT NULL,
    UNIQUE(project_id, name),
    FOREIGN KEY(resource_provider_definition_id) REFERENCES resource_provider_definitions(id),
    FOREIGN KEY(project_id) REFERENCES projects(id)
);

CREATE TABLE agent_instance_resource_attachments (
    id TEXT PRIMARY KEY,
    agent_instance_id TEXT NOT NULL,
    resource_provider_instance_id TEXT NOT NULL,
    surface_name TEXT NOT NULL,
    capabilities_json TEXT NOT NULL,
    status TEXT NOT NULL CHECK(status IN ('Attached', 'Detached')),
    attached_at TEXT NOT NULL,
    detached_at TEXT NOT NULL,
    FOREIGN KEY(agent_instance_id) REFERENCES agent_instances(id),
    FOREIGN KEY(resource_provider_instance_id) REFERENCES resource_provider_instances(id)
);

CREATE UNIQUE INDEX one_active_resource_per_instance_surface
ON agent_instance_resource_attachments(agent_instance_id, surface_name)
WHERE status = 'Attached';

CREATE TABLE runtime_instances (
    id TEXT PRIMARY KEY,
    agent_instance_id TEXT NOT NULL,
    agent_revision_id TEXT NOT NULL,
    backend TEXT NOT NULL,
    workspace_path TEXT NOT NULL,
    status TEXT NOT NULL CHECK(status IN ('Provisioning', 'Active', 'Stopped', 'Failed')),
    started_at TEXT NOT NULL,
    stopped_at TEXT NOT NULL,
    failure_reason TEXT NOT NULL,
    FOREIGN KEY(agent_instance_id) REFERENCES agent_instances(id),
    FOREIGN KEY(agent_revision_id) REFERENCES agent_revisions(id)
);

CREATE UNIQUE INDEX one_active_runtime_per_agent_instance
ON runtime_instances(agent_instance_id)
WHERE status IN ('Provisioning', 'Active');

CREATE TABLE agent_runs (
    id TEXT PRIMARY KEY,
    runtime_instance_id TEXT NOT NULL,
    agent_instance_id TEXT NOT NULL,
    agent_revision_id TEXT NOT NULL,
    status TEXT NOT NULL CHECK(status IN ('Starting', 'Running', 'Completed', 'Stopped', 'Failed')),
    process_id INTEGER,
    started_at TEXT NOT NULL,
    finished_at TEXT NOT NULL,
    exit_code INTEGER,
    failure_reason TEXT NOT NULL,
    FOREIGN KEY(runtime_instance_id) REFERENCES runtime_instances(id),
    FOREIGN KEY(agent_instance_id) REFERENCES agent_instances(id),
    FOREIGN KEY(agent_revision_id) REFERENCES agent_revisions(id)
);

CREATE UNIQUE INDEX one_active_run_per_agent_instance
ON agent_runs(agent_instance_id)
WHERE status IN ('Starting', 'Running');
