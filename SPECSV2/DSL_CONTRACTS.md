# DSL Contracts

Status: draft v2

## Purpose

The Hephaistos DSL is the executable product contract layer above the Layer 1 API.

It describes components, actions, flows, policies, scenarios, effects, events, mocks, and invariants in product terms. It does not replace the Layer 1 RPC API. It compiles to, validates against, or drives the protobuf/Connect contracts that form the concrete system boundary.

The rule is:

```txt
DSL describes intent, orchestration, tests, and constraints.
Protobuf/Connect defines the typed API and wire contract.
Rust implements the deterministic Layer 1 control plane.
```

## Contract Stack

The POC contract stack is:

```txt
DSL layer
  - components
  - actions
  - flows
  - scenarios
  - effects
  - invariants
  - mocks

Protocol contract layer
  - protobuf messages
  - Connect/gRPC services
  - protobuf JSON/text fixtures

Implementation layer
  - Rust services
  - SQLite metadata
  - Cedar authorization
  - deterministic audit events
  - mocked component backends where needed

Formal layer
  - TLA+ model of core Layer 1 state transitions
```

## Relationship To Protobuf And Connect

Protobuf and Connect are the canonical external contract for Layer 1.

The first service set should include:

```txt
IdentityService
ProjectService
RepositoryService
AgentService
PolicyService
BindingService
ActionService
AuditService
ScenarioService
```

The DSL references these services and actions by stable names. A DSL action is valid only if it maps to a concrete protobuf RPC method or to an explicitly declared mock action.

Example relationship:

```txt
DSL action: git.commit_files
RPC method: hephaistos.v1.ActionService.ExecuteAction
Action kind: GIT_COMMIT_FILES
Policy action: Action::"repo.write"
Events:
  - ActionRequested
  - PolicyDecisionRecorded
  - GitCommitRecorded | ActionDenied | ActionFailed
```

## What The DSL Describes

The DSL should describe:

- components;
- actions;
- action inputs and outputs at the product level;
- required policy decisions;
- expected effects;
- emitted events;
- failure modes;
- bindings between primitives;
- flows spanning multiple actions;
- mock behavior;
- scenarios and expected traces;
- invariants that should also appear in the TLA+ model when they affect Layer 1 safety.

The DSL should not describe:

- how Git stores data internally;
- how SQLite tables are arranged;
- how Connect serializes messages;
- how VM networking works internally;
- how Telegram polling works;
- how an LLM reasons.

## Initial DSL Form

The POC should avoid designing a custom parser.

Initial DSL files may use a constrained data format that maps cleanly to protobuf messages:

```txt
contracts/components.textproto
contracts/actions.textproto
contracts/flows.textproto
contracts/scenarios/*.textproto
```

JSON protobuf fixtures are also acceptable where easier for tooling:

```txt
contracts/scenarios/agent_denied_protected_branch.json
```

The important constraint is that DSL documents are loaded into typed protobuf-defined structures, not untyped ad hoc maps.

## Components

A component is a declared capability provider. It can be backed by a real service, an in-process Rust implementation, a mock, an external service, or a future runtime-local service.

Example component shape:

```txt
component GitForge {
  kind: mock
  provides:
    - repo.register
    - git.commit_files
    - git.read_file
  requires:
    - IdentityService
    - PolicyService
    - AuditService
  emits:
    - RepositoryRegistered
    - GitCommitRecorded
    - ActionDenied
}
```

For the Layer 1 POC, GitForge is a mock implementation behind real action contracts.

## Actions

Every sensitive cross-component operation is an action.

An action contract should define:

- stable action name;
- protobuf request and response type;
- actor type;
- resource type;
- policy action;
- required bindings;
- effects;
- events;
- failure codes;
- idempotency expectations.

Initial action set:

```txt
identity.create_user
project.create
repo.register
agent.register
binding.create
policy.attach
action.execute git.commit_files
policy.explain
audit.list
scenario.run
```

## Flows

A flow is an orchestration-level product script composed of deterministic Layer 1 actions.

Initial flow:

```txt
create_project_with_agent
  - identity.create_user
  - project.create
  - repo.register
  - agent.register
  - binding.create Agent -> Project
  - policy.attach
```

Flows are not authority. Every step still passes through Layer 1 policy and audit.

## Scenarios

Scenarios are executable fixtures that prove contracts behave as expected.

Initial scenarios:

```txt
agent_can_write_allowed_branch
agent_cannot_write_protected_branch
unbound_agent_cannot_act_on_project
denied_action_records_audit_event
successful_action_records_effect_trace
secret_reference_is_not_logged
```

The scenario runner should use the same Connect service surface as the CLI where practical. In-process execution is acceptable for fast tests if it uses the same service implementations.

## Policy

Cedar is part of the POC, not a later replacement.

The DSL may declare required policy checks, but Cedar is the authorization engine for the first implementation.

Minimum authorization question:

```txt
Can subject perform action on resource in context?
```

Example dimensions:

```txt
subject: User | Agent | ServiceAccount
action: repo.write | repo.read | project.manage | agent.invoke
resource: Project | Repository | Branch | Runtime | Asset | SecretRef
context:
  transport
  project
  branch
  binding ids
```

Layer 1 owns the final allow or deny behavior. Cedar evaluates policy; it does not execute effects.

## Formal Model

TLA+ starts with the POC.

The first model should cover core Layer 1 state transitions, not concrete Git, VM, or network internals.

Initial invariants:

```txt
Denied actions produce no effects.
Every executed action has a prior allowed policy decision.
Protected branches are not mutated without permission.
Secrets are never emitted into audit events.
Every effect has an audit event.
Revoked bindings do not authorize future actions.
```

F* is intentionally not part of the first POC. It may be reconsidered later for small trusted kernels such as capability algebra, secret redaction, or audit-safe event construction.

## Spec Browser

The DSL should eventually power a spec browser that renders:

- components;
- actions;
- required policies;
- events;
- effects;
- flows;
- scenarios;
- mocks;
- implementations;
- recent traces.

This is deferred from the first implementation but should shape how contract metadata is stored.

## POC Success Criteria

The DSL contract layer is successful in the POC when:

- contracts load into typed protobuf-backed structures;
- invalid action references are rejected;
- scenarios can drive Layer 1 through the same action surface as the CLI;
- Cedar policy decisions are visible in scenario traces;
- audit events record requested, denied, succeeded, and failed actions;
- the TLA+ model captures the safety properties for the implemented action slice.

