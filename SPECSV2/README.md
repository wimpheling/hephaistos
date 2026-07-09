# Hephaistos v2 Specification

Status: draft v2

Date: 2026-07-08

## Purpose

Hephaistos is an open operating layer for code-owned agents, repositories, runtimes, assets, and conversations.

The v2 framing starts from a stronger separation:

```txt
Layer 1: deterministic control plane
Layer 2: permissioned agent ecology
Layer 3: project and VM-local services
```

The control plane is the minimal OS. It must remain usable when no LLM is available, when API keys are missing, when agents are broken, when a VM is wedged, or when policy denies all agent action. Agents can pilot the system, but they do not own the emergency controls.

## Core Thesis

Some primitives cannot be avoided:

- identity and permissions;
- transports and conversations;
- Git repositories;
- agents;
- policy;
- VM/runtime management;
- snapshots;
- assets and artifacts;
- secrets;
- backup and restore;
- observability and audit;
- deterministic control-plane API.

Everything else should be modeled as composition over these primitives.

## Product Shape

The old v0.1 spec centered on:

```txt
project -> workflow -> run -> snapshot
```

The v2 model centers on:

```txt
identity -> transport -> conversation -> repo/project/agent context
         -> policy-gated actions
         -> runtime, snapshot, asset, secret, backup, and audit effects
```

CLI runs still matter, but they are one transport/action path among many. The main user experience is talking to agents and repositories through controlled channels.

## Layers

### Layer 1: Minimal OS / Core

Layer 1 is deterministic, menu-based or command-based, and not dependent on LLM behavior.

It owns the security boundary, system registry, policy enforcement, API, transports, repositories, VM resources, assets, snapshots, secrets, backups, and observability.

See [LAYER1_CORE.md](./LAYER1_CORE.md).

### Layer 2: Permissioned Agent Ecology

Layer 2 is where agents live, get registered, get assigned to projects, receive policies, expose actions, and optionally provide custom UI.

Agents are code, usually backed by Git repositories. Projects can use global registered agents or project-local agents.

See [LAYER2_AGENTS.md](./LAYER2_AGENTS.md).

### Layer 3: VM And Project Services

Layer 3 is the scoped execution environment: VMs, project-local services, webservers, tool servers, previews, notebooks, browser profiles, and runtime-local state.

Access to these services is mediated by Layer 1.

See [LAYER3_VM_SERVICES.md](./LAYER3_VM_SERVICES.md).

### DSL Contract Layer

The DSL contract layer describes components, actions, flows, policies, scenarios, effects, mocks, and invariants above the concrete protobuf/Connect API.

It is not a replacement for the Layer 1 service contract. The service contract is protobuf over Connect/gRPC; the DSL compiles to, validates against, or drives that API.

See [DSL_CONTRACTS.md](./DSL_CONTRACTS.md).

### Layer 1 POC Plan

The first implementation target is a high-level Layer 1 proof of concept using Rust, protobuf/Connect, SQLite, Cedar, and TLA+.

See [LAYER1_POC_PLAN.md](./LAYER1_POC_PLAN.md).

## Cross-Cutting Primitives

The primitives that cross all layers are defined in [PRIMITIVES.md](./PRIMITIVES.md).

The major relationships are expressed as bindings:

```txt
Agent bound to Project
Transport bound to Agent
SecretRef bound to Agent/Project/Runtime
Runtime bound to Project
Snapshot bound to RepoRef and RuntimeManifest
Asset bound to Run/Repo/Snapshot/Conversation
Policy bound to every sensitive relationship
```

## Design Pressure

Hephaistos should remain open and composable:

- normal Git for source custody;
- normal CI for validation where possible;
- OCI images or VM images for runtime packaging where useful;
- external secret providers where possible;
- external model and agent libraries where useful;
- custom UIs and services without bypassing the control plane.

But the core must remain small, deterministic, recoverable, and hard to brick.
