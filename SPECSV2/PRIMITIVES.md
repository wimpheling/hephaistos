# Core Primitives

This file defines the unavoidable primitives for the v2 model.

## Identity

Represents a human user, service account, agent identity, or transport identity.

Identity is used for auth, policy, audit, and scoped access.

## User

A human account known to Hephaistos.

Users can own projects, invoke agents, manage resources, approve actions, and access services depending on policy.

## Transport

A channel through which users and agents interact.

Examples:

- CLI;
- local web;
- SSH;
- Telegram;
- email;
- API client;
- custom UI.

Transport adapters belong to Layer 1 because they affect identity, auth, routing, and audit.

## Conversation

A message context connecting identities, transports, agents, projects, assets, and actions.

A conversation can produce:

- agent actions;
- Git changes;
- runs;
- snapshots;
- assets;
- policy decisions;
- audit events.

## Repository

A Git repository managed or registered by Hephaistos.

Repositories can contain projects, agents, policy, or ordinary source.

## Project

A repository-backed unit that agents can operate on.

A project may define workflows, project-local agents, runtime manifests, services, assets, and policies.

## Agent

A code-owned actor that can participate in conversations and request actions through Layer 1.

Agents are usually Git-backed and may be global or project-local.

## Policy

Deterministic rules that decide what users, agents, transports, projects, runtimes, assets, and secrets may do.

Policy should be versionable and auditable. It may be stored in a dedicated Git repository.

## Binding

A first-class relationship between primitives.

Bindings are central because most Hephaistos behavior is controlled relationship management.

Examples:

```txt
Agent -> Project
Agent -> Policy
Transport -> Agent
Transport -> Project
SecretRef -> Agent
RuntimeProfile -> Project
Snapshot -> CodeRef
Asset -> Run
Service -> RuntimeInstance
User -> Role
```

Bindings should be inspectable, revocable, and auditable.

## Runtime

The abstraction for execution environments.

Runtime is generic at the product level and may be backed by microVMs, local VMs, remote sandboxes, or explicit development fallbacks.

## Runtime Profile

Reusable runtime configuration:

- backend;
- base image;
- resource limits;
- network policy;
- mounted workspace behavior;
- secret injection mode;
- snapshot policy;
- service exposure rules.

## Runtime Manifest

Project or agent-declared runtime expectations:

- language runtime versions;
- package manager;
- OS image hints;
- system packages;
- tool requirements;
- service definitions;
- compatibility markers.

## Runtime Instance

A concrete running or stopped execution environment.

## Snapshot

A captured runtime state.

Snapshots are distinct from Git history. They may be associated with code refs, manifests, runs, agents, users, and assets.

## Asset

A managed output or durable object that is not source code and not merely a VM snapshot.

Examples:

- generated reports;
- screenshots;
- recordings;
- datasets;
- indexes;
- browser exports;
- build outputs;
- generated dashboards;
- uploaded files;
- attachments.

Assets need provenance, retention, backup, access control, and optional content-addressed storage.

## Artifact

A run-produced asset.

Artifact can be a subtype or source category of Asset.

## SecretRef

A reference to a secret value.

Secret values should not be treated as ordinary project config. SecretRefs can point to environment variables, `.env` files, encrypted local storage, or external secret providers.

## Backup

A restorable package or manifest describing enough state to reconstruct a system, project, agent, or repo.

Backup covers metadata and references as well as durable objects.

## Restore Report

The result of restore planning or execution.

It should report:

- restored objects;
- missing secrets;
- unavailable images;
- missing snapshots;
- incompatible runtime manifests;
- failed mirrors;
- skipped assets;
- policy warnings.

## Event

A structured observability record.

Events support audit, debugging, backup history, security review, and later telemetry export.

## Service

A networked process exposed from a runtime instance.

Services should be reached through Layer 1 mediation unless explicitly configured otherwise.

