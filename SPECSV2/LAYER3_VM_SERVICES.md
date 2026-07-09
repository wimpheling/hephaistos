# Layer 3: VM And Project Services

Layer 3 is the scoped execution environment.

It includes VMs, project-local services, preview servers, tool servers, notebooks, browser profiles, runtime state, and generated interfaces.

Layer 3 can be flexible and agent-driven, but access is mediated by Layer 1.

## Responsibilities

Layer 3 hosts:

- agent execution environments;
- project workspaces;
- custom webservers;
- internal tools;
- MCP or tool servers;
- browser profiles;
- preview applications;
- notebooks;
- generated dashboards;
- local databases;
- downloaded documentation;
- caches;
- temporary and durable runtime state.

## VM Runtime

Hephaistos should model a generic runtime abstraction while preferring strong isolation.

The product language should be:

```txt
Runtime
RuntimeProfile
RuntimeManifest
RuntimeInstance
Snapshot
SnapshotFork
```

MicroVMs may be the preferred backend, but the model should not hard-code one backend's vocabulary into the product.

Possible backends:

- microVM runtime;
- local VM runtime;
- remote sandbox provider;
- host-process development fallback;
- container-inside-VM packaging;
- OCI image as input artifact.

Host-process execution should be clearly labeled as an unsafe development fallback.

## Scoped Services

Projects and agents may start webservers or other services inside the VM.

Examples:

- custom agent UI;
- repo documentation browser;
- issue triage dashboard;
- browser automation control panel;
- generated preview app;
- notebook server;
- local vector search service;
- tool server.

These services should not be exposed directly by default.

Access path:

```txt
VM service -> Hephaistos reverse proxy -> auth/session/policy -> user or agent
```

Layer 1 should know which service exists, who owns it, which project it belongs to, which runtime instance hosts it, and which identities may access it.

## Accounts And Access

Layer 3 services should be scoped to Hephaistos identities.

The same user, agent, and policy model should apply whether access comes from:

- CLI;
- local web;
- Telegram;
- another transport;
- custom agent UI;
- agent-to-service call.

No VM-local service should become an untracked alternate permission system unless explicitly configured.

## Snapshots

Snapshots capture runtime state, not source truth.

Snapshots should track:

- runtime backend;
- base image;
- runtime manifest;
- project ref;
- code ref;
- creating run or action;
- creating agent or user;
- parent snapshot;
- compatibility metadata;
- retention policy;
- backup status.

Snapshots can be loosely coupled with Git refs by default, with explicit flows to fork Git and runtime state together.

## Assets And Artifacts

Layer 3 may create files, exports, generated UIs, screenshots, recordings, datasets, reports, indexes, and other outputs.

These should become Layer 1 assets when they need identity, retention, provenance, sharing, backup, or policy.

Do not hide important generated outputs only inside Git or VM snapshots unless the user chooses that lifecycle.

## Cleanup And Debugging

Layer 1 must be able to inspect and clean Layer 3 resources.

Required operations:

- list runtime instances;
- inspect runtime state;
- stop or restart runtime;
- list services;
- inspect service routing;
- revoke service access;
- list snapshots;
- fork snapshot;
- delete snapshot;
- list assets;
- delete assets;
- inspect provenance;
- collect logs;
- run health checks.

These operations must remain available without agent cooperation.

