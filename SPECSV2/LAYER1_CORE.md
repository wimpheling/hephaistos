# Layer 1: Minimal OS / Core

Layer 1 is the deterministic control plane.

It must work without an LLM. It is the emergency mode of the system and the security boundary for all higher layers.

## Requirements

Layer 1 must remain usable when:

- no model API keys are configured;
- an agent repository is broken;
- an agent loops or misbehaves;
- policy denies all agent action;
- a VM fails to boot;
- transport integrations are partially down;
- the system is offline except local access;
- a restore is being performed on a fresh machine.

The interface can be CLI, TUI, local web, SSH, Telegram, or another transport, but the operations themselves must be deterministic.

## Responsibilities

Layer 1 owns:

- identity, users, sessions, API tokens, and service accounts;
- authentication and authorization;
- policy evaluation and enforcement;
- audit logging;
- transport registration and routing;
- conversation registry and message metadata;
- Git repository registration, hosting, mirroring, and API;
- project registry;
- agent registry and assignment metadata;
- VM/runtime registry;
- snapshot lifecycle;
- asset and artifact registry;
- secret references and injection rules;
- backup and restore;
- observability events and logs;
- health checks, cleanup, and doctor commands;
- plugin or extension installation for control-plane features;
- deterministic local API.

Agents may request actions through Layer 1, but Layer 1 executes or denies those actions deterministically.

## Data Model

Layer 1 should use a real database for metadata. SQLite is the default candidate.

The database tracks metadata and relationships, while durable objects can live in specialized storage:

```txt
Git repos       -> bare repos / worktrees
VM snapshots    -> runtime-specific snapshot storage
assets          -> blob store or filesystem
secrets         -> external providers, encrypted local store, or env refs
logs            -> files plus indexed metadata
metadata        -> SQLite
```

The DB should not become the only backup source. It should be part of a restore model that also accounts for repositories, snapshots, assets, logs, policies, and secret references.

## Deterministic UI

Layer 1 should expose menu-based or command-based operations.

Examples:

- list users;
- list projects;
- inspect repo health;
- add or remove transport binding;
- inspect policy decision;
- pause an agent;
- revoke a token;
- stop a VM;
- fork or delete a snapshot;
- inspect assets;
- run backup health check;
- restore from backup manifest;
- show audit events.

This UI can be surfaced through many transports, but should not require an agent to interpret natural language.

## Git Management

Git is a Layer 1 primitive.

Layer 1 should own:

- local bare repositories;
- repository registration;
- clone and push access;
- branch and commit metadata;
- mirror configuration;
- backup health;
- commit-to-run and commit-to-snapshot traceability;
- deterministic Git API for agents and transports.

Agents can pilot Git actions, but Layer 1 enforces permissions and records audit events.

## Runtime, Assets, And Snapshots

Layer 1 owns the resource registry.

It should track:

- VM/runtime instances;
- runtime profiles;
- base image references;
- runtime manifests;
- snapshots;
- snapshot forks;
- assets;
- artifacts;
- resource ownership;
- retention and cleanup policy;
- provenance.

This makes it possible to clean, debug, inspect, and restore resources without relying on the agents that created them.

## Secrets

Secrets are references, not ordinary config values.

Layer 1 owns:

- secret references;
- secret scopes;
- provider configuration;
- injection policy;
- restore-time missing-secret reports;
- secret access audit events;
- redaction rules for controlled logs.

Layer 1 may start with environment variables and `.env` files, but the model should allow external providers.

## Backup And Restore

Backup is part of the core OS.

Layer 1 should answer:

```txt
Can this system, project, agent, or repo be reconstructed on a fresh machine?
```

Backup metadata should include:

- repositories;
- project manifests;
- policy repos;
- agent registrations;
- transport bindings;
- runtime metadata;
- VM image references;
- snapshots;
- assets;
- run metadata;
- logs;
- secret references;
- schedules;
- restore warnings.

Raw secret values should not be exported by default.

## Observability

Layer 1 must be observable before it is smart.

It should record:

- user actions;
- agent actions;
- transport events;
- message routing;
- policy decisions;
- Git operations;
- VM lifecycle events;
- snapshot lifecycle events;
- asset creation and deletion;
- secret access events;
- backup and restore events;
- run events;
- errors and degraded health.

The first format can be simple structured events. OpenTelemetry export can come later.

## Plugins And Extensions

Cumbersome or privileged integrations belong in Layer 1 only when they affect the control plane.

Examples:

- transport adapters;
- secret provider integrations;
- backup storage providers;
- runtime backends;
- Git hosting adapters;
- observability exporters;
- auth providers.

The default preference remains normal ecosystem tools: Git, CI, OCI images, VM images, external secret managers, and ordinary code libraries.

