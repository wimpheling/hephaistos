# Layer 1 POC Plan

Status: draft v2

## Goal

Build a high-level Layer 1 proof of concept that demonstrates a deterministic control plane for identities, projects, repositories, agents, bindings, policy decisions, action execution, scenarios, and audit traces.

The first target slice:

```txt
A user creates a project, registers a repository, registers an agent, binds the agent to the project, attaches policy, requests a mocked git.commit_files action, and inspects whether Layer 1 allowed or denied the action and what audit events were recorded.
```

This POC proves the control-plane shape. It does not prove production Git hosting, VM management, transport integrations, or agent execution.

## Stack Choices

The POC stack is:

```txt
Core implementation: Rust
Contract language: protobuf service definitions
RPC protocol: Connect/gRPC via connect-rust
CLI: Rust client over the Layer 1 Connect API
Database: SQLite
Policy engine: Cedar
Formal model: TLA+
Scenario fixtures: protobuf text or protobuf JSON
```

F* is not part of the first POC.

## Architecture

Layer 1 should be implemented as a Rust core library with two execution modes:

```txt
In-process mode
  - fast tests
  - scenario runner
  - no network required

Server mode
  - hephd Connect server
  - heph CLI client
  - future local web or external clients
```

The CLI is the first real transport. It should call the same service surface that other transports will call later.

```txt
heph CLI
  -> Connect client
  -> hephd / in-process service
  -> Layer 1 service implementation
  -> Cedar authorization
  -> SQLite metadata
  -> audit events
```

## Initial Repository Layout

Candidate layout:

```txt
proto/hephaistos/v1/
  identity.proto
  project.proto
  repository.proto
  agent.proto
  binding.proto
  policy.proto
  action.proto
  audit.proto
  scenario.proto

crates/
  heph-core/
  heph-db/
  heph-policy/
  heph-contracts/
  heph-server/
  heph-cli/

contracts/
  components.textproto
  actions.textproto
  scenarios/

formal/
  tla/
    Layer1ControlPlane.tla
    Layer1ControlPlane.cfg
```

This can start as a single Rust crate if the ceremony slows down the first slice, but the module boundaries should match this layout.

## Real In The POC

The POC should implement:

- protobuf service definitions;
- generated Rust service/client types;
- Connect server;
- CLI transport;
- SQLite metadata store;
- identity and user registry;
- project registry;
- repository registry;
- agent registry;
- binding registry;
- Cedar policy loading and evaluation;
- action executor;
- audit/event log;
- contract loader/checker;
- scenario runner;
- TLA+ model for the implemented state transitions.

## Mocked Or Deferred

The POC should mock or defer:

- real Git hosting;
- real branch storage;
- real VM/runtime backend;
- real secret provider;
- Telegram, SSH, email, and web transports;
- custom agent UI;
- model-backed agent execution;
- asset blob storage beyond metadata stubs;
- backup and restore implementation.

The mocked Git action must still go through real Layer 1 authorization, action execution, and audit recording.

## Users And Identity

Users live in Layer 1.

The POC should implement an in-process `IdentityService` backed by SQLite. It is a service boundary even when running inside the same binary.

Initial identity types:

```txt
User
AgentIdentity
ServiceAccount
TransportIdentity
```

The CLI may use an explicit local actor flag before real authentication exists:

```txt
heph --as alice project create demo
```

This is not final auth. It is a deterministic POC mechanism for exercising identity, policy, and audit.

## Initial Services

The first protobuf/Connect services should be:

```txt
IdentityService
ProjectService
RepositoryService
AgentService
BindingService
PolicyService
ActionService
AuditService
ScenarioService
```

The service definitions are the canonical Layer 1 API contract.

## Initial Primitives

The first persistent primitives:

```txt
Identity
User
Agent
Project
Repository
Policy
Binding
ActionRequest
PolicyDecision
Event
Scenario
```

Runtime, SecretRef, Snapshot, and Asset can appear as protobuf and database stubs only when needed by scenarios.

## Initial Actions

The first action set:

```txt
identity.create_user
project.create
repo.register
agent.register
binding.create
policy.attach
git.commit_files
policy.explain
audit.list
scenario.run
```

`git.commit_files` is the primary cross-cutting test action. It should require:

- an actor identity;
- an agent identity when invoked by an agent;
- a project;
- a repository;
- an agent-project binding;
- a Cedar allow decision;
- an audit trace.

## Cedar Policy Scope

Cedar is mandatory in the first vertical slice.

The first policy model should answer:

```txt
Can subject perform action on resource in context?
```

Initial policy actions:

```txt
project.manage
agent.register
agent.bind
repo.read
repo.write
audit.read
policy.explain
scenario.run
```

The first branch protection rule should be expressed through Cedar context:

```txt
branch = "main"
protected = true
```

Layer 1 must record both allow and deny decisions.

## Audit And Events

Every action request must produce structured audit events.

Minimum event fields:

```txt
event_id
timestamp
actor_identity
transport
action_name
target_resource
decision
policy_ref
input_summary
effect_summary
failure_code
correlation_id
```

Secret values must never appear in audit fields. Only SecretRef identifiers are allowed.

## Scenarios

Initial executable scenarios:

```txt
agent_can_write_allowed_branch
agent_cannot_write_protected_branch
unbound_agent_cannot_act_on_project
denied_action_records_audit_event
successful_action_records_effect_trace
secret_reference_is_not_logged
```

Scenarios should run through `ScenarioService` and be invocable from the CLI:

```txt
heph scenario run agent_cannot_write_protected_branch
```

## TLA+ Scope

TLA+ is mandatory in the first POC, but the first model must stay small.

The model should include:

- identities;
- projects;
- agents;
- bindings;
- policy decisions;
- action requests;
- effects;
- audit events.

Initial invariants:

```txt
Denied actions produce no effects.
Every executed action has a prior allowed policy decision.
Protected branches are not mutated without permission.
Secrets are never emitted into audit events.
Every effect has an audit event.
Revoked bindings do not authorize future actions.
```

The first CI check may run TLC over a bounded model.

## CLI Shape

Candidate command shape:

```txt
heph user create alice
heph project create demo --as alice
heph repo register demo ./demo.git --as alice
heph agent register coder --as alice
heph bind agent coder project demo --as alice
heph policy attach demo policies/demo.cedar --as alice
heph action execute git.commit_files --project demo --repo demo --branch main --agent coder --as alice
heph audit list --project demo --as alice
heph policy explain repo.write --project demo --repo demo --branch main --agent coder --as alice
heph scenario run agent_cannot_write_protected_branch
```

The CLI syntax can change during implementation. The service contract is more important than the exact command names.

## Implementation Phases

### Phase 1: Skeleton

- create Rust workspace;
- add protobuf files;
- add generation via buf or prost-compatible tooling;
- create Connect server skeleton;
- create CLI skeleton;
- add SQLite connection and migrations;
- add basic structured error model.

### Phase 2: Registries

- implement users and identities;
- implement projects;
- implement repositories;
- implement agents;
- implement bindings;
- persist all registry records in SQLite.

### Phase 3: Policy And Audit

- load Cedar schema and policies;
- evaluate first authorization requests;
- record policy decisions;
- record audit events for all action requests.

### Phase 4: Action Execution

- implement `ActionService.ExecuteAction`;
- implement mocked `git.commit_files`;
- enforce binding and policy checks;
- record allowed, denied, succeeded, and failed traces.

### Phase 5: DSL And Scenarios

- define protobuf-backed DSL scenario structures;
- load scenario fixtures;
- run scenarios through service implementations;
- validate expected events, decisions, and effects.

### Phase 6: TLA+

- write the initial Layer 1 state-machine model;
- encode the first invariants;
- add a local check command;
- optionally wire the check into CI once CI exists.

## Non-Goals

The POC does not attempt:

- production authentication;
- remote multi-user deployment;
- a real Git server;
- real VM or microVM management;
- real secret storage;
- real Telegram, SSH, email, or web transport;
- real agent runtime;
- custom agent UI;
- backup and restore;
- complete policy administration UX;
- F* verification.

## Success Criteria

The POC is successful when:

- Layer 1 exposes a Connect API from protobuf contracts;
- the CLI can drive the first end-to-end slice;
- SQLite stores primitives, bindings, decisions, and events;
- Cedar allows and denies actions;
- denied actions produce no mocked Git effect;
- successful actions produce an effect and audit trace;
- scenarios can be loaded and executed;
- the TLA+ model checks the matching safety invariants for the slice.

