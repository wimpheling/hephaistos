# Hephaistos

Hephaistos is an experimental operating layer for code-owned agents, repositories, runtimes, assets, and conversations.

This repository currently contains the **Layer 1 proof of concept** from `SPECSV2/LAYER1_POC_PLAN.md`: a deterministic control plane defined by protobuf/Connect contracts, implemented in Rust, backed by SQLite, authorized with Cedar, audited through structured events, and checked against a small TLA+ model.

## Current Shape

```txt
DSL / contract fixtures
  -> protobuf / Connect API
  -> Rust Layer 1 services
  -> SQLite metadata
  -> Cedar policy decisions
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

## Requirements

- Rust 1.95+ recommended.
- `protoc` on `PATH`.
- Java for the TLA+ checker script.
- Network access the first time `scripts/check-tla.sh` downloads `tla2tools.jar`.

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

contracts/
  Protobuf-backed contract fixtures.

formal/tla/
  TLA+ model for the Layer 1 control-plane slice.

scripts/check-tla.sh
  Downloads/caches tla2tools.jar and runs TLC.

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
scripts/check-tla.sh
```

