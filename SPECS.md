# Hephaistos Specification

Status: draft v0.1

Date: 2026-07-05

## 1. Purpose

Hephaistos is local-first infrastructure for code-owned AI agents.

The core belief is:

> Agents are software projects. They should be written as code, reviewed as code, versioned as code, tested as code, backed up as code, and deployed like normal software.

Hephaistos is not primarily an agent framework, a memory product, a personality engine, or a plugin marketplace. It is the operational substrate around agent projects: source custody, isolated execution, secret injection, backup/restore, scheduling, logs, and run metadata.

The first user-facing agent language is TypeScript. The infrastructure users do not normally edit directly should be Rust-owned.

## 2. Core Architecture

Hephaistos is built around four infrastructure pillars:

```txt
Hephaistos = Git forge
           + microVM runtime
           + secrets broker
           + backup/restore manager
           + policy/audit layer
```

### 2.1 Git Forge

The Git forge owns source custody for agent projects:

- local bare repositories;
- SSH Git remotes;
- GitHub/GitLab mirroring;
- commit-to-run traceability;
- branch and experiment workflows;
- source backup health.

The forge is not trying to copy GitHub, GitLab, Gitea, or Forgejo feature-by-feature. Its primary job is to make agent code durable, inspectable, restorable, and tied to runtime history.

### 2.2 MicroVM Runtime

The runtime owns isolated execution:

- sandbox creation;
- workflow execution;
- logs and artifacts;
- network policy;
- resource limits;
- base images;
- snapshots;
- snapshot forks;
- compatibility metadata between code and runtime state.

Agents often need a computer, not just a process. The runtime should therefore model machine state explicitly instead of pretending Git alone captures everything.

### 2.3 Secrets Broker

The secrets broker owns how sensitive values reach runs:

- secret references and scopes;
- provider integrations;
- environment injection;
- VM/runtime injection;
- redaction;
- restore-time missing-secret reporting;
- future audit and rotation.

For MVP, Hephaistos can start as a broker over environment variables and `.env` files. The design should still leave room for OS keychains, SOPS, 1Password, Vault, Doppler, and similar providers.

### 2.4 Backup/Restore Manager

The backup manager answers one question:

> Can this agent be restored on a fresh machine and keep running?

That requires more than Git mirroring. A useful backup covers:

- Git repositories;
- project manifests;
- runtime database metadata;
- VM base image references;
- snapshots/checkpoints;
- run logs and artifacts;
- schedules;
- secret references;
- mirror configuration.

Raw secret values are special. By default, backup should preserve secret references and report missing secrets during restore, rather than silently exporting sensitive values.

### 2.5 Policy And Audit Layer

The policy/audit layer ties the pillars together:

- which workflows can use which secrets;
- which code refs can use which snapshots;
- whether host-process fallback is allowed;
- which egress domains are allowed;
- whether mirror failures block health checks;
- which snapshot policy applies;
- which run used which code, image, snapshot, input, and secret references.

This does not need to be a complex policy language in v0.1. It does need to be a first-class concept so the system does not become a pile of unrelated booleans.

## 3. Positioning

Hermes and OpenClaw-style tools are mostly agent runtimes and operational shells. They provide a place where an agent can live, receive input, execute tools, remember, schedule tasks, and communicate across channels.

Hephaistos keeps the local-first CLI spirit, but changes the product philosophy:

- no built-in `SOUL.md`;
- no built-in long-term memory system;
- no implicit self-improvement loop;
- no fancy plugin layer as a primary extension model;
- no hidden agent framework that owns the loop;
- agents and workflows are ordinary code projects;
- runtime state is explicit and restorable;
- runtime behavior is inspectable and scriptable.

The relationship with `boring-agent-framework` is important:

- `boring-agent-framework` gives primitives for sessions, routines, rewrites, token accounting, and explicit model context.
- It intentionally does not own the loop.
- Hephaistos should own runtime concerns around those loops: isolated execution, task runs, scheduling, logs, project registration, configuration, secrets, backups, and client/server access.

## 4. Product Principles

1. Local-first.
   The CLI must be the primary interface. A user should be able to install Hephaistos on a laptop or VPS and operate it over SSH.

2. Code-first.
   An agent is a project directory, not an entry in a hidden database. The source of truth is code plus explicit project config.

3. Versionable by default.
   The happy path should produce a Git-friendly project. Runtime state, logs, secrets, and generated artifacts must be clearly separated from source.

4. Explicit runtime.
   Hephaistos may provide scheduling, task execution, persistence, and logs, but it should not hide control flow inside magical agent abstractions.

5. Bring normal libraries.
   Users should install npm packages and write code instead of installing Hephaistos-specific plugins whenever possible.

6. Client/server from the start.
   Even if the first client is only a CLI, the core runtime should expose a stable local API so future clients are easier.

7. Small MVP.
   The first version should run code-owned agents well before adding messaging channels, dashboards, marketplaces, or advanced distributed execution.

8. Rust-owned infrastructure.
   Surfaces that users do not normally edit directly should be implemented in Rust when practical: server, scheduler, process supervision, persistence glue, and Git forge. User-authored agent code remains TypeScript-first for reach.

9. Restorable by design.
   A backed-up agent should be restorable on a fresh machine with clear reporting for missing secrets, unavailable images, or incompatible snapshots.

10. Policy before magic.
   Snapshot behavior, secret access, egress, host fallback, and mirror behavior should be controlled through explicit policy.

## 5. Non-goals For MVP

Hephaistos v0.1 should not include:

- built-in memory comparable to `MEMORY.md`, user profiles, or autonomous recall;
- built-in persona file comparable to `SOUL.md`;
- autonomous skill creation;
- a plugin marketplace;
- Telegram, Discord, Slack, WhatsApp, Signal, or email gateways;
- multi-machine distributed scheduling;
- a browser GUI;
- a full workflow graph engine;
- a full GitHub/GitLab/Forgejo replacement;
- hosted cloud accounts;
- model provider abstraction beyond what the agent code or chosen libraries provide;
- a visual workflow builder;
- automatic migration from Hermes or OpenClaw.

Some of these may become later features, but they should not distort the runtime MVP.

## 6. Core Concepts

### 6.1 Agent Project

An agent project is a directory containing source code, package metadata, Hephaistos metadata, and optional tests.

Example:

```txt
my-agent/
  hephaistos.toml
  package.json
  src/
    index.ts
    workflows/
      daily-report.ts
      triage-inbox.ts
  test/
  .env.example
  .gitignore
```

The project owns:

- its dependencies;
- its model calls;
- its tools;
- its prompts;
- its workflow code;
- its tests;
- its persistence decisions, unless it opts into Hephaistos-provided storage helpers later.

Hephaistos owns:

- Git forge registration and source custody metadata;
- project discovery and registration;
- task invocation;
- task lifecycle state;
- sandbox runtime selection;
- process supervision;
- logs and run history;
- scheduling;
- local API;
- CLI commands;
- runtime configuration;
- secrets injection policy;
- backup and restore policy.

### 6.2 Workflow

A workflow is an exported callable unit in an agent project.

For MVP, a workflow should be a TypeScript function with a predictable shape:

```ts
export async function run(input: unknown, context: HephaistosContext) {
  // User-owned code.
}
```

The exact signature is open, but it should satisfy:

- serializable input;
- serializable output;
- access to run metadata;
- access to logging;
- cancellation signal;
- access to secrets and environment through explicit APIs or environment injection;
- no requirement to subclass an agent base class.

### 6.3 Run

A run is one execution of a workflow.

A run should have:

- stable run ID;
- project ID;
- workflow name;
- input payload;
- status;
- start time;
- end time;
- exit code or structured error;
- logs;
- output payload if successful;
- failure metadata if failed;
- cancellation state;
- retry metadata if retries are introduced;
- code ref and Git commit when available;
- base image ID;
- start snapshot ID when available;
- end snapshot ID when produced;
- snapshot policy.

Initial statuses:

```txt
queued
running
succeeded
failed
canceled
timed_out
```

### 6.4 Schedule

A schedule triggers workflow runs.

For MVP, built-in cron is likely worth including because scheduled automations are a core agent runtime use case. It should be explicit, inspectable, and disabled by default until configured.

A schedule should include:

- schedule ID;
- project ID;
- workflow name;
- cron expression;
- timezone;
- input payload;
- enabled flag;
- next run time;
- last run ID;
- misfire behavior.

### 6.5 Workflow ABI

The runtime needs a stable boundary between Hephaistos and user-owned workflow code.

For MVP, the workflow ABI should answer:

- how input is passed to the workflow;
- how output is returned;
- how logs are emitted;
- how cancellation is signaled;
- how errors are serialized;
- how the workflow receives run metadata;
- how Hephaistos distinguishes workflow output from ordinary stdout.

Recommendation:

- Hephaistos launches a small runner process inside the project directory.
- The runner imports the configured workflow module.
- Input is provided as JSON through stdin or a temp file.
- Output is returned as a framed JSON message, not by scraping arbitrary stdout.
- stdout/stderr are still captured as logs.
- Structured logs are emitted through the provided `context.log` API.
- Cancellation uses `AbortSignal` inside the runner and process termination as the hard fallback.

Open issue: whether the first ABI should use Node IPC, stdin/stdout framing, temp files, or a local socket. Stdin/stdout framing is portable, but Node IPC may be simpler while the executor is Node-only.

### 6.6 Sandbox Runtime

Agents execute code, call tools, create files, install dependencies, use browsers, and may process untrusted or partially trusted inputs. Hephaistos therefore needs an isolated runtime primitive.

The default long-term primitive should be microVM-backed sandboxes, not host processes or containers. Containers may be useful as an image format or inner packaging unit, but they should not be treated as the security boundary for agent execution.

The sandbox runtime should expose:

- create sandbox;
- start sandbox;
- execute command or workflow runner;
- stream logs;
- copy files in and out;
- inject environment and secret handles;
- configure network policy;
- set CPU, memory, disk, and timeout limits;
- snapshot;
- restore;
- fork snapshot;
- destroy.

Candidate backends:

1. Firecracker.
   Strong Linux/KVM production baseline and industry standard, but only provides part of the product surface. Hephaistos would still own image lifecycle, workspace mounting, networking, egress policy, secrets proxying, snapshot packaging, logs, and cleanup.

2. CubeSandbox.
   A higher-level sandbox service for AI agents with RustVMM/KVM, snapshots, cloning, egress controls, credential handling, and E2B-compatible concepts. Useful to study or support as a backend, but should not define the Hephaistos runtime contract.

3. Microsandbox.
   Local-first microVM runtime for untrusted workloads with SDKs and OCI-oriented workflows. A strong candidate for developer-machine usage.

4. SmolVM.
   Portable, stateful microVM-oriented machine model with local execution, network-off defaults, and packaged machine concepts. A strong candidate for agent computers, persistent state, and snapshot/fork workflows.

5. Host process.
   Unsafe development fallback only. It may be useful for fast local iteration but must be clearly marked as non-isolated.

Recommendation:

- define a `SandboxRuntime` abstraction before committing all product behavior to one microVM implementation;
- make microVM execution the normal security model for agent runs;
- keep a host-process executor only as an explicit development fallback;
- start with one practical backend, then add adapters rather than rewriting the runtime around each microVM tool;
- record enough metadata on every run to connect code, image, input, and sandbox state.

### 6.7 Code And Snapshot Lineages

Hephaistos is Git-based, but agent state is not only source code. Agents may accumulate runtime state such as package caches, browser profiles, local databases, downloaded documentation, generated artifacts, and tool state.

Git refs and runtime snapshots should therefore be separate versioned lineages:

```txt
CodeRef      = repo + branch/tag/commit
SnapshotRef  = sandbox image/checkpoint lineage
RunContext   = CodeRef + SnapshotRef + input + policy
```

They are loosely coupled by default. Any compatible code ref should be able to run against any compatible snapshot unless project policy forbids it.

Hephaistos may provide coupled flows when the user wants them:

```txt
hephaistos fork main experiment/foo --with-snapshot latest-success
```

That command would:

- create Git branch `experiment/foo`;
- fork the latest successful snapshot from `main`;
- bind `experiment/foo` to the new snapshot as its default runtime state;
- leave the binding as metadata that users can override later.

Snapshot policies:

```txt
ephemeral
  Start clean, destroy after run.

snapshot_on_success
  Start from the selected checkpoint and save a new checkpoint only if the run succeeds.

snapshot_always
  Save state even when the run fails, mainly for debugging.

manual_snapshot
  Save only when the user or workflow explicitly requests it.

persistent
  Reuse a long-lived sandbox for an agent/project.
```

Recommendation:

- default to `ephemeral` for untrusted or unknown projects;
- support `snapshot_on_success` for agent workflows that benefit from durable machine state;
- treat snapshot forks as runtime-state forks, not Git forks;
- provide commands that can fork Git and snapshots together for ergonomic experiment flows;
- warn when a snapshot was created by a different commit or runtime manifest than the run is using;
- allow project policy to escalate compatibility warnings into hard failures.

## 7. MVP Surface

### 7.1 CLI

The CLI is the primary UX.

Candidate commands:

```txt
hephaistos init [path]
hephaistos project add <path>
hephaistos project list
hephaistos project inspect <project>
hephaistos run <project> <workflow> [--input file.json]
hephaistos runs list [--project project]
hephaistos runs inspect <run-id>
hephaistos logs <run-id> [-f]
hephaistos sandbox list
hephaistos sandbox inspect <sandbox-id>
hephaistos snapshot list [--project project]
hephaistos snapshot fork <snapshot-id> <name>
hephaistos schedule add <project> <workflow> --cron "0 9 * * *" [--input file.json]
hephaistos schedule list
hephaistos schedule enable <schedule-id>
hephaistos schedule disable <schedule-id>
hephaistos serve
hephaistos status
hephaistos doctor
hephaistos config get <key>
hephaistos config set <key> <value>
```

Open issue: whether `hephaistos run` should start an embedded server automatically, connect to a daemon, or directly execute the workflow.

### 7.2 Local Server API

Hephaistos should expose a local API even if only the CLI uses it at first.

Recommendation for MVP:

- HTTP over localhost or Unix domain socket;
- JSON request/response;
- Server-Sent Events or WebSocket for log streaming later;
- stable internal OpenAPI-style contract once the surface settles.

Initial resources:

- projects;
- workflows;
- runs;
- logs;
- sandboxes;
- snapshots;
- schedules;
- config;
- health/status.

### 7.3 Runtime State

Runtime state should live outside agent project source trees by default.

Candidate default:

```txt
~/.hephaistos/
  config.json
  hephaistos.db
  logs/
  runs/
  sandboxes/
  snapshots/
  cache/
```

Agent projects remain Git-friendly. Hephaistos runtime state is local operational data, not source code.

Open issue: whether projects can opt into storing run artifacts or snapshot metadata inside the project, for example under `.hephaistos/`, when the user wants portable development snapshots.

### 7.4 Project Config

Candidate `hephaistos.toml`:

```toml
name = "my-agent"

[workflows.daily-report]
module = "./src/workflows/daily-report.ts"
handler = "run"
snapshot_policy = "snapshot_on_success"

[workflows.triage-inbox]
module = "./src/workflows/triage-inbox.ts"
handler = "run"
snapshot_policy = "ephemeral"

[[schedules]]
id = "daily-report-weekdays"
workflow = "daily-report"
cron = "0 9 * * 1-5"
timezone = "Europe/Lisbon"
enabled = false
```

JSON is acceptable, but TOML is preferred for the first manifest because it is readable, comment-friendly, and safer to load than executable TypeScript config.

Open issue: how much configuration belongs in the project manifest versus the runtime database, especially schedules.

### 7.5 Agent Execution

MVP should run TypeScript agent projects because TypeScript has better reach for v1 and aligns with `boring-agent-framework`.

The runtime infrastructure itself should be Rust-first. Hephaistos can be a Rust server and task supervisor that launches Node.js to execute TypeScript workflows.

The normal execution path should run that Node.js workflow runner inside a sandbox, preferably a microVM-backed sandbox. Running directly on the host is a development fallback, not the target security model.

Execution requirements:

- run TypeScript without a build step during development;
- support built JavaScript for production;
- stream stdout/stderr;
- capture structured output;
- enforce timeout;
- support cancellation;
- separate environment/secrets from source;
- handle concurrent runs predictably;
- avoid one failed workflow killing the server;
- run inside an isolated sandbox by default;
- record code ref, image, and snapshot metadata.

Candidate execution strategies:

1. Rust supervisor launching Node.js inside a microVM sandbox.
   Preferred direction for agent execution. Rust owns host-side orchestration; the workflow runner executes inside an isolated machine.

2. Rust supervisor launching Node.js child processes.
   Useful fallback architecture. Rust owns process lifecycle, persistence, cancellation, logs, concurrency, and scheduling. Node.js only executes user-authored workflow code through a small runner.

3. Node.js server and child processes.
   Lower initial implementation complexity, but conflicts with the desired Rust ownership of infrastructure surfaces.

4. Worker threads.
   Lower process overhead, but weaker isolation and harder dependency/project boundary handling.

5. External workflow engine such as Temporal, Hatchet, Inngest, BullMQ, or graphile-worker.
   Strong durability and retries, but may pull in Redis/Postgres/service dependencies that conflict with local-first simplicity.

Recommendation for v0.1:

- implement the Hephaistos server, scheduler, and supervisor in Rust;
- execute TypeScript workflows through Node.js using a stable runner ABI;
- design the executor around a `SandboxRuntime` abstraction;
- make microVM-backed execution the target runtime;
- use SQLite for run metadata;
- avoid Redis/Postgres in the first install path.

### 7.6 Scheduling

Cron should probably be built in for MVP because scheduled automations are a defining runtime capability.

Recommendation:

- server-owned scheduler;
- schedules stored in SQLite;
- cron expressions plus timezone;
- schedule execution creates ordinary runs;
- all scheduled runs appear in the same run history as manual runs.

Open issues:

- misfire behavior when the server was offline;
- whether schedules run only while `hephaistos serve` is active;
- whether a daemon is required for schedules to be reliable;
- whether systemd/launchd integration should be generated by install scripts.

### 7.7 Storage

MVP storage should be boring.

Recommendation:

- SQLite for runtime metadata;
- filesystem for raw logs and run artifacts;
- no embedded vector database;
- no hidden memory database;
- no cloud sync;
- explicit backup guidance.

### 7.8 Secrets Broker

MVP must not encourage committing secrets. Hephaistos should treat secrets as references with controlled injection, not as ordinary project config.

Minimum:

- `.env.example` in generated projects;
- `.env` in generated `.gitignore`;
- secret names and scopes;
- runtime env injection for runs;
- VM/sandbox injection path;
- log redaction;
- restore-time reporting for missing secrets;
- docs that secret values are user-owned;
- avoid storing plaintext secrets in project config.

Open issue: whether Hephaistos should manage secrets in v0.1 or only pass through environment variables.

Recommendation:

- v0.1 should pass through environment variables and project-local `.env`;
- add OS keychain, `pass`, 1Password, Doppler, SOPS, or Vault integrations later as normal libraries or optional adapters.

### 7.9 Logs And Observability

MVP should provide:

- run stdout/stderr capture;
- structured log events from workflow context;
- `hephaistos logs <run-id>`;
- `hephaistos logs <run-id> -f`;
- run duration and status;
- failure message and stack when available.

Later:

- traces;
- token and cost accounting;
- OpenTelemetry export;
- web dashboard;
- alerting hooks.

### 7.10 Install And Update

An install path is essential even for MVP.

Candidate install goals:

- one command install for macOS, Linux, WSL;
- clear manual install path through npm;
- no root requirement;
- `hephaistos doctor` verifies the Rust binary, Node.js, package manager, SQLite access, config directory, and project health.

Open issue: distribution strategy.

Options:

- standalone Rust binary;
- npm package that downloads or wraps the Rust binary for TypeScript developers;
- Cargo install for developers comfortable with Rust;
- Homebrew later;
- Docker image later.

Recommendation:

- v0.1 should produce a standalone Rust CLI/server binary;
- npm distribution can exist as a convenience wrapper because agent authors will already have Node.js;
- package manager is npm-compatible for generated agent projects, with pnpm recommended for repository development.

### 7.11 Runtime Controls

MVP should include a few runtime controls from the start:

- per-run timeout;
- maximum concurrent runs, globally;
- maximum concurrent runs per project;
- cancellation;
- manual retry of failed runs;
- no automatic retries by default.

Open issue: whether retry policy should live in project config, schedule config, or run request options.

Recommendation:

- v0.1 supports manual retry only;
- automatic retries can be added after error classification and idempotency guidance exist.

### 7.12 Input And Output Schemas

Workflow inputs and outputs should be JSON-serializable.

Workflow code should be able to declare input and output schemas with normal TypeScript validation libraries such as Zod or Valibot.

Open issue: should Hephaistos require schemas?

Recommendation:

- do not require schemas in v0.1;
- make Zod or Valibot the recommended path for input and output validation;
- allow other normal TypeScript libraries such as TypeBox or JSON Schema;
- generated templates should include a small validation example;
- the runtime should store raw JSON input/output and expose validation errors when user code throws them.

## 8. Client/Server Architecture

### 8.1 Does Hephaistos Need A Daemon?

Open question.

A daemon helps with:

- reliable schedules;
- long-running runs;
- log streaming;
- future non-CLI clients;
- stable API endpoint;
- remote operation over SSH tunnels;
- process supervision.

A daemon hurts:

- install complexity;
- debugging simplicity;
- lifecycle management across macOS/Linux/Windows;
- surprising background behavior;
- MVP scope.

Recommendation:

- implement a server process from the start;
- do not require a permanently installed daemon for the first manual-run experience;
- allow `hephaistos serve` to run in the foreground;
- make CLI commands auto-connect to a running server;
- for commands that do not need schedules or background durability, allow direct or ephemeral server execution if practical;
- add `hephaistos service install` later to create systemd/launchd units.

This keeps the API boundary clean without making background services mandatory on day one.

## 9. Security Model

MVP must be honest: running an agent project means running local code.

Minimum security posture:

- project registration should make the trust boundary explicit;
- do not execute unregistered arbitrary paths silently;
- show which project and workflow will run;
- support per-run timeout;
- prefer microVM-backed execution for agent runs;
- clearly label host-process execution as unsafe development mode;
- record sandbox backend, base image, and snapshot IDs for runs;
- avoid storing secrets in logs where possible;
- redact common secret-looking env values in Hephaistos-controlled logs;
- generated `.gitignore` must exclude `.env`, local runtime directories, and logs;
- no remote API listener by default.

Open question: sandbox backend.

Options:

- Firecracker backend;
- CubeSandbox backend;
- Microsandbox backend;
- SmolVM backend;
- host process development fallback.

Recommendation:

- do not pretend containers are the security boundary for agent execution;
- make the trust model clear when using the host-process fallback;
- design the executor around microVM-backed sandboxing from the start.

## 10. Backup/Restore Manager

Backup and restore are part of the product identity, not documentation polish.

Generated projects should:

- initialize Git by default or strongly prompt the user;
- include `.gitignore`;
- include `.env.example`;
- include a README;
- include at least one test example;
- keep runtime state out of Git;
- support `hephaistos doctor` checks for uncommitted source changes before destructive operations.

The backup manager should cover:

- Git repositories and mirror state;
- project manifests;
- runtime database metadata;
- VM base image references;
- snapshots and checkpoints;
- run logs and artifacts;
- schedule definitions;
- secret references;
- restore reports for missing secrets, images, or incompatible snapshots.

Open issue: which backup commands belong in v0.1?

Possible commands:

```txt
hephaistos backup project <project>
hephaistos backup runtime
hephaistos backup verify
hephaistos restore <backup-id>
hephaistos doctor backup
```

Recommendation:

- v0.1 should provide Git-friendly defaults and backup health checks;
- restore design should exist before snapshot storage format stabilizes;
- explicit backup/restore commands can arrive after the first runtime path, but the data model should not make restore an afterthought.

## 11. Custom Git Server / Git Forge

Hephaistos should treat Git self-hosting as a core primitive, not as an afterthought. The custom Git server is the Hephaistos Git forge: a small, agent-focused forge for source custody, backups, run reproducibility, and mirroring.

The long-term product direction is to provide a custom Git server for agent projects and workflows. This sounds close to building a GitHub alternative, but the constraints are different from GitLab, Forgejo, Gitea, or GitHub:

- the primary object is an agent project, not a general-purpose organization repository;
- the primary user flow is local/CLI-first, not browser-first collaboration;
- the server exists to protect code ownership, versioning, backups, and runtime reproducibility;
- mirroring to external forges such as GitHub and GitLab is a first-class backup and publishing path;
- agent run history, schedules, environment metadata, and project versions may need to relate cleanly;
- the system can optimize for single-user, small-team, VPS, and homelab deployments before enterprise forge features;
- code review, issues, pull requests, CI, package registries, wikis, and social features are not automatically in scope.

The first Git primitive should be small:

- create or register a bare Git repository for an agent project;
- expose SSH-based Git remote access;
- allow `git push` and `git clone`;
- keep project source separate from runtime state;
- record the Git commit used for each run when available;
- make `hephaistos doctor` detect whether a project has a remote backup;
- configure one or more mirror remotes, starting with GitHub and GitLab;
- push mirrors manually or after successful local pushes;
- report mirror status and last successful sync;
- make generated projects easy to connect to the local Hephaistos Git remote.

Possible commands:

```txt
hephaistos git init <project>
hephaistos git remote <project>
hephaistos git mirror add <project> <remote-url>
hephaistos git mirror sync <project>
hephaistos git mirror list <project>
hephaistos git list
hephaistos git doctor <project>
```

Open issues:

- whether the Git server belongs in v0.1 or immediately after the runtime MVP;
- whether it should run inside `hephaistos serve` or a separate service;
- whether SSH support should use the system `sshd`, an embedded SSH server, or both;
- how authentication should work for single-user VPS installs;
- whether Hephaistos should store repositories under `~/.hephaistos/git/` by default;
- whether mirroring should be push-only, bidirectional, or push-only by default with explicit pull/import commands;
- whether mirrors should be automatic on every push, scheduled, manual, or policy-based;
- how GitHub/GitLab credentials should be stored and rotated;
- whether mirror failures should block local pushes or only mark backup health as degraded;
- how much forge behavior should exist beyond Git transport and metadata.

Recommendation:

- design the runtime metadata to store `gitRemote`, `mirrorRemotes`, `currentCommit`, and `dirty` state from day one;
- do not build the full custom Git server before the basic workflow runtime works;
- implement a minimal SSH Git remote early, because it reinforces the product thesis that agents are code projects that must be versioned and backed up;
- make mirroring push-only at first, with GitHub and GitLab treated as external backup/publishing targets rather than the source of truth.

## 12. Minimal Project Template

`hephaistos init` should generate:

```txt
my-agent/
  README.md
  hephaistos.toml
  package.json
  tsconfig.json
  src/
    workflows/
      hello.ts
  test/
    hello.test.ts
  .env.example
  .gitignore
```

The hello workflow should:

- accept JSON input;
- return JSON output;
- write one structured log line;
- demonstrate use of `boring-agent-framework` only if it does not make the first example too large.

## 13. Implementation Language Split

Hephaistos should separate the language users author agents in from the language used for runtime infrastructure.

Rust-owned surfaces:

- CLI binary;
- local server;
- scheduler;
- run supervisor;
- sandbox runtime abstraction;
- microVM backend adapters;
- secrets broker;
- backup/restore manager;
- policy and audit layer;
- image and runtime manifest handling;
- SQLite persistence layer;
- log capture and streaming;
- Git forge;
- Git mirror orchestration;
- service installation helpers.

TypeScript-owned surfaces:

- generated agent project template;
- user-authored workflows;
- workflow runner shim loaded by Node.js;
- optional SDK types for `HephaistosContext`;
- examples using `boring-agent-framework`, Zod, or Valibot.

This split keeps the operational core small, fast, and self-contained while preserving TypeScript as the approachable language for agent authors.

## 14. Suggested Internal Packages

Initial monorepo shape:

```txt
hephaistos/
  SPECS.md
  Cargo.toml
  crates/
    hephaistos-cli/
    hephaistos-server/
    hephaistos-core/
    hephaistos-executor-node/
    hephaistos-sandbox/
    hephaistos-sandbox-firecracker/
    hephaistos-secrets/
    hephaistos-backup/
    hephaistos-policy/
    hephaistos-images/
    hephaistos-scheduler/
    hephaistos-git-forge/
  packages/
    sdk/
    project-template/
  examples/
    hello-agent/
```

Package responsibilities:

- `hephaistos-core`: shared Rust types, config loading, run model, API contract.
- `hephaistos-cli`: command-line interface.
- `hephaistos-server`: local API, run orchestration, persistence.
- `hephaistos-executor-node`: Rust executor that launches Node.js workflow runner processes inside the selected sandbox.
- `hephaistos-sandbox`: sandbox runtime trait, metadata, snapshot policy, and compatibility logic.
- `hephaistos-sandbox-firecracker`: first-party Firecracker backend candidate if chosen.
- `hephaistos-secrets`: secret references, scopes, providers, injection, and redaction.
- `hephaistos-backup`: backup manifests, restore plans, verification, and backup health.
- `hephaistos-policy`: policy evaluation and audit event types.
- `hephaistos-images`: base image references, runtime manifests, and image compatibility metadata.
- `hephaistos-scheduler`: cron and schedule handling.
- `hephaistos-git-forge`: minimal Git hosting, remote management, and mirroring.
- `sdk`: TypeScript types and workflow runner shim.
- `project-template`: init templates.

Decision: Hephaistos should use a monorepo from the start.

Recommendation:

- keep the monorepo package count small at first;
- prefer real package boundaries where they match runtime boundaries;
- avoid splitting purely cosmetic modules into packages.

## 15. MVP Acceptance Criteria

Hephaistos v0.1 is useful when a developer can:

1. Install the CLI.
2. Run `hephaistos init my-agent`.
3. See a Git-friendly TypeScript project.
4. Add or edit a workflow as normal TypeScript.
5. Run a workflow from the CLI with JSON input.
6. Inspect run status and logs.
7. Register an existing project.
8. Run the local server explicitly.
9. Add a cron schedule.
10. Leave the server running on a VPS and have schedules create runs.
11. Back up agent source with Git without accidentally committing secrets or runtime junk.
12. See which Git commit a run used when the project is a Git repository.
13. See which sandbox backend, base image, and snapshot a run used.
14. Choose at least `ephemeral` or `snapshot_on_success` snapshot policy for a workflow or run.
15. Inject a named secret into a run without committing the secret value.
16. Run a backup health check that reports Git mirror, runtime metadata, snapshot, and missing-secret status.

## 16. Open Questions

### 16.1 Runtime Executor

What should execute tasks in v0.1?

Options:

- Rust supervisor launching Node.js inside a microVM sandbox;
- Rust supervisor launching Node.js child processes as unsafe development fallback;
- Node.js server and child processes;
- worker threads;
- external job runner;
- full workflow engine.

Current recommendation: Rust supervisor launching Node.js inside a sandbox, with host-process execution available only as an explicit development fallback.

### 16.2 Daemon

Should Hephaistos install a daemon?

Current recommendation: keep this open for now. Provide `hephaistos serve` first while testing whether manual runs should go through the server, use an ephemeral server, or bypass the server entirely.

### 16.3 Cron

Should cron be built in?

Current recommendation: yes. It is core to local agent runtimes. The scheduler can be simple, but it should exist.

### 16.4 Config Format

Should project config be TOML, JSON, or executable TypeScript?

Current decision: prefer TOML, with JSON as an acceptable alternative. Avoid executable TypeScript config for discovery metadata in v0.1.

### 16.5 Package Manager

Should Hephaistos standardize on npm, pnpm, or Bun?

Current recommendation: Rust infrastructure is built and distributed as a binary. Generated agent projects remain npm-compatible and should not require a nonstandard JavaScript runtime. Use pnpm for repo development if desired.

### 16.6 Persistence

Should run logs and outputs live only in `~/.hephaistos`, or can project-local state be enabled?

Current recommendation: default to `~/.hephaistos`; allow explicit project-local artifacts later.

### 16.7 Secrets

Should Hephaistos manage secrets or only inject environment variables?

Current recommendation: v0.1 only passes through environment variables and `.env`. Secret managers can be normal libraries or optional integrations later.

### 16.8 BAF Coupling

Should Hephaistos require `boring-agent-framework`?

Current recommendation: generated templates can use it, but the runtime should not require every workflow to use it. Hephaistos runs code; BAF helps users write clear agent code.

### 16.9 Remote Clients

How much should the MVP prepare for non-CLI clients?

Current recommendation: define a local API now, but do not build a web UI or messaging gateway in v0.1.

### 16.10 Sandbox Backend

Which microVM backend should Hephaistos use first?

Options:

- Firecracker for Linux/KVM production baseline;
- CubeSandbox as a higher-level sandbox service/backend;
- Microsandbox for local-first developer workflows;
- SmolVM for portable and stateful agent machines;
- host process only as a development fallback.

Current recommendation: keep the backend open while defining the `SandboxRuntime` abstraction. The runtime model should assume microVM isolation even if the first local implementation includes a host-process fallback.

### 16.11 Install Script

What is the minimum credible installer?

Current recommendation: standalone Rust binary first, plus `hephaistos doctor`. npm and curl installers can wrap binary distribution once the package and service lifecycle are stable.

### 16.12 Testing Generated Agents

Should `hephaistos init` include tests?

Current recommendation: yes. This reinforces the project identity: agents are code and should be testable.

### 16.13 Schedule Ownership

Should schedules live in project config, runtime database, or both?

Current recommendation: keep this open. Project config is better for versioning intended automation; the runtime database is better for operational state, enable/disable flags, last run IDs, and local overrides.

### 16.14 Workflow Signature

What is the exact workflow function signature?

Current recommendation: keep the signature small and explicit, and let workflows declare schemas with Zod or Valibot. A candidate shape is:

```ts
export const inputSchema = z.object({});
export const outputSchema = z.object({});

export async function run(input: Input, context: HephaistosContext): Promise<Output> {
  // User-owned code.
}
```

### 16.15 Custom Git Server / Git Forge

How much custom Git hosting belongs in the first usable product?

Current recommendation: record Git metadata in v0.1, then add a minimal custom SSH Git server as the next primitive. The Git forge should mirror to GitHub and GitLab, but should not copy GitHub/GitLab feature-by-feature; design for agent project custody, backup, reproducibility, and local-first operation.

### 16.16 Code/Snapshot Coupling

How tightly should Git refs and runtime snapshots be coupled?

Current recommendation: keep them loosely coupled by default. Provide explicit coupled flows when useful, such as forking a Git branch and a snapshot together for an experiment. Record compatibility metadata and warn when code and snapshot lineage diverge.

### 16.17 Snapshot Policy

Which snapshot policies should v0.1 support?

Current recommendation: support `ephemeral` and `snapshot_on_success` first. Add `snapshot_always`, `manual_snapshot`, and `persistent` once the lifecycle and storage model are proven.

### 16.18 Backup/Restore Scope

What must be restorable in v0.1?

Current recommendation: at minimum, define the backup manifest and restore plan format before implementation hardens. The first implementation can start with health checks and Git/runtime metadata, but the model must account for repositories, manifests, runtime DB metadata, snapshots, logs/artifacts, schedules, mirror config, and secret references.

### 16.19 Policy Layer

How formal should policy be in v0.1?

Current recommendation: avoid a full policy language at first. Use structured TOML/runtime settings for snapshot policy, secret access, egress, host fallback, mirror failure behavior, and schedule behavior, then emit audit events whenever those policies affect a run.

### 16.20 Image And Runtime Manifest

How should base images and runtime compatibility be described?

Current recommendation: define a runtime manifest that records Node.js version, package manager, expected OS image, required system packages, schema markers, and compatibility hints. Runs should warn when the selected snapshot was created from a different manifest hash.

### 16.21 Network Policy

What network behavior should sandboxes have by default?

Current recommendation: keep this open. For safety, the architecture should support network-off, allowlist, and unrestricted modes. Agent workflows that use model APIs or browsers will need ergonomic egress configuration.

### 16.22 Artifact Manager

How should run artifacts differ from logs, outputs, source code, and snapshots?

Current recommendation: treat artifacts as first-class run outputs with retention, export, backup, and restore metadata. Do not hide generated files inside Git or VM snapshots unless the user explicitly chooses that lifecycle.

## 17. References Checked

- Hermes Agent GitHub README, checked 2026-07-05: https://github.com/nousresearch/hermes-agent
- Boring Agent Framework GitHub README and SPEC, checked 2026-07-05: https://github.com/wimpheling/boring-agent-framework
