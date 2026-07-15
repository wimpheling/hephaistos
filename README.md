# Hephaistos

Hephaistos is an experimental operating layer for code-owned agents, repositories, runtimes, resources, and conversations.

This repository contains the Layer 1 proof of concept from `SPECSV2/LAYER1_POC_PLAN.md`. Its contract is protobuf/Connect, its control plane is Rust and SQLite, authorization uses Cedar for the original repository action slice, and its safety model is traced across TLA+, a Kani-verified rules crate, and executable Rust scenarios.

## Current Architecture

```txt
repository + agent.toml
  -> AgentDefinition (logical identity)
  -> AgentRevision (immutable retained Git commit)
  -> AgentInstance (persistent configuration and revision pin)
  -> RuntimeInstance (ephemeral execution environment)
  -> AgentRun (one launched agent process)

AgentInstance
  -> named ResourceProviderInstance attachments
  -> SQLite / Filesystem / mediated external handles
```

The protobuf API is the transport contract. The CLI uses generated Connect clients; it does not call the application directly.

Implemented services:

- `IdentityService`
- `ProjectService`
- `RepositoryService`
- `AgentService` (compatibility path for the first action POC)
- `AgentDefinitionService`
- `AgentInstanceService`
- `ResourceProviderService`
- `RuntimeService`
- `BindingService`
- `PolicyService`
- `ActionService`
- `AuditService`
- `ScenarioService`

## Agent Model

A repository exposes an agent with a strict `agent.toml` manifest:

```toml
schema_version = 1
name = "blogger"
entrypoint = "bin/blogger"
runtime_profile = "host-process-dev"

[[resources]]
surface = "content"
provider_kind = "sqlite"
capabilities = ["read", "write"]

[[resources]]
surface = "publishing"
provider_kind = "cdn"
capabilities = ["publish"]
```

Importing a definition resolves the requested branch, tag, or ref to a commit ID, reads and validates the manifest at that exact commit, validates that the entrypoint exists, and retains the commit under `refs/hephaistos/agent-revisions/<revision-id>`.

`AgentDefinition` is the logical repository-owned definition. Each import creates an immutable `AgentRevision`. `AgentInstance` pins one revision explicitly. Moving or force-rewriting the original branch does not alter existing instances. Changing an instance requires the explicit upgrade operation, which only accepts another revision of the same definition and rejects upgrades while a runtime is active.

An instance is deleted through lifecycle states rather than SQL cascade:

```txt
Active -> Deleting -> stop runtime -> detach resources -> Deleted
```

The row, revision pin, run history, attachments, and audit history remain as tombstones. Exclusive resources with `destroy_with_owner=true` are destroyed. Shared resources and resources configured not to follow their owner are retained. A provider can also be explicitly deleted, but only when it has no active attachments.

## Resources And Runtime

`ResourceProviderDefinition` declares a provider kind, plugin reference, and capabilities. `ResourceProviderInstance` is project-scoped state with `Exclusive` or `Shared` ownership. Attachments bind one declared agent surface to one live provider and validate project scope, provider kind, and capabilities.

Current built-in adapters:

- SQLite creates and destroys a real SQLite file.
- Filesystem creates and destroys a real directory.
- CDN creates a mediated endpoint handle; it does not expose raw secret values.

Secret references remain opaque metadata. A real secret provider and credential injection boundary are not implemented yet.

The development runtime checks out the pinned commit into an isolated workspace and launches its entrypoint as a host process. It records both `RuntimeInstance` and `AgentRun`, and SQLite plus the rules kernel enforce at most one provisioning or active runtime per instance. This backend is deliberately named `host-process-dev-unsafe`: it is useful for the POC but is not a VM or security boundary. Only the `host-process-dev` profile is accepted.

## Verification Stack

```txt
TLA+
  abstract multi-step state machine

heph-rules + Kani
  pure Rust transition guards checked over symbolic inputs

Rust scenarios
  concrete traces through Git, SQLite, resources, runtimes, and audit

verification map
  explicit links among invariants, proofs, scenarios, and workflows
```

The working method is:

1. State an invariant and workflow.
2. Model multi-step behavior in `formal/tla/Layer1ControlPlane.tla`.
3. implement transition guards as pure functions in `heph-rules`.
4. Verify those functions with Kani symbolic harnesses.
5. Exercise the concrete application with a Rust scenario.
6. Link all artifacts in `verification/invariants.toml` and `verification/workflows.toml`.

This is traceable, layered verification, not a proof that the TLA+ specification and the entire Rust application are equivalent. TLA+ checks the bounded abstract transition system. Kani verifies the compiled pure Rust guards. Scenarios test the integration between those guards and the stateful implementation.

The lifecycle model currently covers immutable revision pins, same-definition upgrades, mutable branch heads, complete resource requirements, one runtime per instance, runtime revision provenance, provider deletion guards, and dependency-free instance finalization.

## Architecture Report

`verification/ARCHITECTURE_REPORT.md` is generated deterministically. Do not edit it manually.

Inputs:

- `verification/invariants.toml`
- `verification/workflows.toml`
- public rule symbols and Kani harnesses in `crates/heph-rules/src/`

Generate and validate it:

```sh
scripts/generate-architecture-report.py
scripts/generate-architecture-report.py --check
scripts/check-verification-map.sh
```

The map checker confirms that every configured TLA+ invariant is documented and that active guarantees point to real Kani harnesses and registered Rust scenarios.

## Requirements

- Rust 1.95+ recommended
- `protoc`
- Git
- Java for TLC
- Kani for Rust verification

Install Kani once if needed:

```sh
cargo install --locked kani-verifier
cargo kani setup
```

The first TLA+ run downloads `tla2tools.jar` into a temporary cache.

## Test The POC

Run the complete verification and test sequence:

```sh
cargo run -q -p heph -- contract check
scripts/check-verification-map.sh
scripts/generate-architecture-report.py --check
scripts/check-tla.sh
scripts/check-kani.sh
cargo test --workspace
```

Run the concrete agent lifecycle scenario directly:

```sh
cargo run -q -p heph -- scenario run-local \
  blogger_revision_resource_runtime_lifecycle
```

That scenario creates a temporary Git repository and checks revision import, branch movement, two pinned instances, concrete SQLite resources, opaque CDN secret references, attachment deletion guards, concurrent runtime denial, explicit upgrade, runtime cleanup during deletion, ownership-driven resource cleanup, and explicit retained-resource deletion.

This is a WIP schema. Migration `0002_agents_resources_runtime.sql` may be rewritten while the model settles. Remove an old local `heph.sqlite` before testing when its schema predates the current migration.

## Run The Connect API

Start the server:

```sh
cargo run -q -p heph -- --db heph.sqlite serve --addr 127.0.0.1:8080
```

In another terminal:

```sh
endpoint=http://127.0.0.1:8080

cargo run -q -p heph -- --endpoint "$endpoint" user create alice
cargo run -q -p heph -- --endpoint "$endpoint" --as alice project create blogs
cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  repo register blogs blogger /path/to/blogger

cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  agent definition register blogs blogger --source-ref HEAD --manifest-path agent.toml
```

The definition response contains `agent_definition.id` and `agent_revision.id`. Use either the definition name and the returned revision ID to create an instance:

```sh
cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  agent instance create blogs blogger blogger <revision-id> my-recipes-blog \
  --config-json '{"theme":"kitchen"}'

cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  provider register sqlite sqlite --plugin-ref builtin:sqlite \
  --capability read --capability write

cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  provider create blogs sqlite recipes-db --destroy-with-owner

cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  provider attach blogs my-recipes-blog recipes-db content \
  --capability read --capability write
```

Attach every resource required by the manifest, then start and stop the agent:

```sh
cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  runtime start blogs my-recipes-blog

cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  runtime stop blogs <runtime-id>
```

Import a newer commit, then upgrade using its returned revision ID:

```sh
cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  agent definition register blogs blogger --source-ref HEAD

cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  agent instance upgrade blogs blogger my-recipes-blog <new-revision-id>
```

Deletion commands:

```sh
cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  agent instance delete blogs my-recipes-blog

cargo run -q -p heph -- --endpoint "$endpoint" --as alice \
  provider delete blogs <provider-instance>
```

## What Is Real

- protobuf/Connect API, generated clients, generated service traits, and CLI transport
- explicit SQLite migrations and persistent lifecycle records
- local Git manifest import, immutable commit IDs, and retention refs
- persistent agent definitions, revisions, instances, runtime instances, and runs
- concrete SQLite and filesystem resource provisioning
- resource scope, capability, ownership, attachment, retention, and deletion rules
- a host-process development runtime that checks out and launches the pinned revision
- structured lifecycle audit events
- Cedar authorization for the original mocked `git.commit_files` action
- Kani-verified pure rules, bounded TLA+ checking, and executable scenarios

## Deferred

- a microVM or container security boundary
- process exit supervision and crash reconciliation
- Cedar authorization for the new lifecycle RPCs
- a stable resource plugin ABI and out-of-process provider protocol
- real secret retrieval and scoped credential injection
- remote Git hosting and real branch mutation (the original `git.commit_files` effect is mocked)
- production-grade recovery for interrupted deletion/provisioning sagas
- Telegram, SSH, email, and web transports
- model-backed agent conversations and custom agent UI
- backup and restore

## Repository Layout

```txt
proto/hephaistos/v1/layer1.proto       Connect API contract
crates/heph/                            app, server, CLI, SQLite, Git, runtime, resources, scenarios
crates/heph-rules/                      pure Kani-verified rules kernel
formal/tla/                             bounded Layer 1 state-machine model
verification/invariants.toml            invariant/proof/scenario mappings
verification/workflows.toml             named verified workflows
verification/ARCHITECTURE_REPORT.md     generated architecture report
scripts/check-kani.sh                   Kani verification
scripts/check-tla.sh                    TLC model checking
scripts/check-verification-map.sh       traceability validation
SPECSV2/                                design specs and POC plan
```
