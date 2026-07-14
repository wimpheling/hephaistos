# Hephaistos

Hephaistos is an experimental operating layer for code-owned agents, repositories, runtimes, assets, and conversations.

This repository currently contains the **Layer 1 proof of concept** from `SPECSV2/LAYER1_POC_PLAN.md`: a deterministic control plane defined by protobuf/Connect contracts, implemented in Rust, backed by SQLite, authorized with Cedar, audited through structured events, checked against a small TLA+ model, and guarded by a Kani-verified rules kernel.

## Current Shape

```txt
DSL / contract fixtures
  -> protobuf / Connect API
  -> Rust Layer 1 services
  -> SQLite metadata
  -> Cedar policy decisions
  -> Kani-verified Layer 1 rules kernel
  -> structured audit events
  -> CLI transport over generated Connect clients
```

Implemented POC services:

- `IdentityService`
- `ProjectService`
- `RepositoryService`
- `AgentService`
- `BindingService`
- `PolicyService`
- `ActionService`
- `AuditService`
- `ScenarioService`

The main implemented action is mocked `git.commit_files`. It still goes through real Layer 1 binding checks, Cedar authorization, action request persistence, and audit logging.

## Verification Stack

The current verification strategy is intentionally layered:

```txt
TLA+
  abstract Layer 1 state-machine safety model

heph-rules + Kani
  concrete Rust decision kernel checked with symbolic inputs

Rust scenarios
  runnable integration traces through the current app, SQLite, Cedar, and audit path

verification map
  explicit links between invariants, Kani proofs, and scenarios
```

The iteration loop is:

1. Define the invariant or rule.
2. Model the state-machine property in TLA+ when it affects Layer 1 behavior across steps.
3. Implement the pure decision rule in `heph-rules`.
4. Verify the Rust rule with Kani.
5. Cover the concrete app path with a Rust scenario.
6. Link the pieces in `verification/invariants.toml`.

This does not claim full end-to-end formal proof of the whole system. It gives a traceable chain:

```txt
abstract invariant
  -> model checked by TLA+
  -> rule-level Rust verified by Kani
  -> integration behavior covered by scenarios
```

Workflows are the next abstraction over this stack. A workflow is a named operation trace, such as “bound agent writes to an allowed branch” or “agent is denied on protected branch,” with explicit guarantees. A workflow should point to guarantee IDs from `verification/invariants.toml` and to concrete scenarios that exercise the path.

The intended shape is:

```toml
[[workflow]]
id = "agent_write_denied_on_protected_branch"
description = "A bound agent requests git.commit_files on main and policy denies it."

steps = [
  "identity.create_user",
  "project.create",
  "repo.register",
  "agent.register",
  "binding.create",
  "policy.attach",
  "action.execute.git_commit_files",
]

guarantees = [
  "effect_requires_allowed_decision",
  "denied_action_has_no_effect",
  "decision_has_audit",
]

scenarios = [
  "agent_cannot_write_protected_branch",
  "denied_action_records_audit_event",
]
```

`verification/workflows.toml` defines current workflows. `scripts/check-verification-map.sh` validates that workflows point to real guarantees and scenarios, and that guarantees point to real TLA+ invariants, Kani proofs, and Rust scenarios.

### Deterministic Report Generation

`verification/ARCHITECTURE_REPORT.md` is generated deterministically. Do not edit it by hand.

Inputs:

- `verification/invariants.toml`
- `verification/workflows.toml`
- `crates/heph-rules/src/lib.rs`

Generate the report:

```sh
scripts/generate-architecture-report.py
```

Verify the checked-in report is current:

```sh
scripts/generate-architecture-report.py --check
```

Validate that report inputs point to real artifacts:

```sh
scripts/check-verification-map.sh
```

Full verification pass for this architecture layer:

```sh
scripts/check-verification-map.sh
scripts/generate-architecture-report.py --check
scripts/check-tla.sh
scripts/check-kani.sh
cargo test --workspace
```

## Requirements

- Rust 1.95+ recommended.
- `protoc` on `PATH`.
- Java for the TLA+ checker script.
- Network access the first time `scripts/check-tla.sh` downloads `tla2tools.jar`.
- Kani for `scripts/check-kani.sh`; install with `cargo install --locked kani-verifier` and `cargo kani setup`.

## Quick Start

Build and test:

```sh
cargo test --workspace
```

Validate DSL/contract fixtures:

```sh
cargo run -q -p heph -- contract check
```

Run the bounded TLA+ model check:

```sh
scripts/check-tla.sh
```

Run the Kani rules-kernel verification:

```sh
scripts/check-kani.sh
```

Check the invariant traceability map:

```sh
scripts/check-verification-map.sh
```

Regenerate the principles-based architecture report:

```sh
scripts/generate-architecture-report.py
```

Check that the checked-in report is current:

```sh
scripts/generate-architecture-report.py --check
```

## Run The Layer 1 Server

Start the Connect server:

```sh
cargo run -q -p heph -- --db heph.sqlite serve --addr 127.0.0.1:8080
```

In another terminal, run the first end-to-end slice through the CLI transport:

```sh
endpoint=http://127.0.0.1:8080

cargo run -q -p heph -- --endpoint "$endpoint" user create alice
cargo run -q -p heph -- --endpoint "$endpoint" --as alice project create demo
cargo run -q -p heph -- --endpoint "$endpoint" --as alice repo register demo demo /tmp/demo.git
cargo run -q -p heph -- --endpoint "$endpoint" --as alice agent register coder
cargo run -q -p heph -- --endpoint "$endpoint" --as alice bind Agent coder active_for Project demo
```

Create a temporary Cedar policy:

```sh
cat > /tmp/heph-demo-policy.cedar <<'EOF'
permit(
    principal == Agent::"coder",
    action == Action::"repo.write",
    resource == Repository::"demo"
) when {
    context.branch == "dev"
};

forbid(
    principal == Agent::"coder",
    action == Action::"repo.write",
    resource == Repository::"demo"
) when {
    context.branch == "main"
};
EOF
```

Attach the policy and request a protected-branch write:

```sh
cargo run -q -p heph -- --endpoint "$endpoint" --as alice policy attach demo-policy /tmp/heph-demo-policy.cedar
cargo run -q -p heph -- --endpoint "$endpoint" --as alice action execute git.commit_files \
  --project demo \
  --repo demo \
  --agent coder \
  --branch main \
  --message "test protected branch"
```

Expected result: the action is denied with `PolicyDenied`, no mocked commit effect is created, and an audit event is recorded.

Inspect audit:

```sh
cargo run -q -p heph -- --endpoint "$endpoint" --as alice audit list --project demo
```

Run a scenario through `ScenarioService`:

```sh
cargo run -q -p heph -- --endpoint "$endpoint" scenario run agent_cannot_write_protected_branch
```

## Repository Layout

```txt
proto/hephaistos/v1/layer1.proto
  Canonical protobuf/Connect API contract.

crates/heph/
  Rust implementation, CLI, Connect server, SQLite store, Cedar policy, scenarios.

crates/heph-rules/
  Pure rules kernel verified with Kani. Cedar results are inputs; Cedar internals are not verified here.

contracts/
  Protobuf-backed contract fixtures.

formal/tla/
  TLA+ model for the Layer 1 control-plane slice.

scripts/check-tla.sh
  Downloads/caches tla2tools.jar and runs TLC.

scripts/check-kani.sh
  Runs Kani over the pure rules kernel.

verification/invariants.toml
  Maps TLA+ invariants to Kani proofs and Rust scenarios.

verification/workflows.toml
  Defines named workflows, their steps, guarantees, and scenarios.

verification/ARCHITECTURE_REPORT.md
  Deterministic report generated from verification metadata and source symbols.

SPECSV2/
  v2 design specs and POC plan.
```

## What Is Real In This POC

- protobuf/Connect service contracts;
- generated Rust clients and server traits;
- CLI transport over generated Connect clients;
- SQLite metadata persistence;
- user, project, repository, agent, binding, policy, action request, policy decision, and audit records;
- Cedar authorization;
- Kani-verified safety envelope around Cedar decisions;
- mocked `git.commit_files`;
- executable scenarios;
- contract validation;
- bounded TLA+ model checking.

## Deferred

- real Git hosting;
- real branch storage;
- VM/runtime backend;
- secret provider;
- Telegram, SSH, email, and web transports;
- custom agent UI;
- model-backed agent execution;
- backup and restore.

## Useful Commands

```sh
cargo run -q -p heph -- --help
cargo run -q -p heph -- scenario list
cargo run -q -p heph -- contract check
cargo test --workspace
scripts/check-kani.sh
scripts/check-tla.sh
scripts/check-verification-map.sh
scripts/generate-architecture-report.py --check
```
