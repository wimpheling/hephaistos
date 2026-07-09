# Layer 2: Permissioned Agent Ecology

Layer 2 is where agents live.

Agents are code-owned, permissioned actors that operate on projects, repositories, runtimes, conversations, assets, and services through Layer 1.

## Agent Types

Hephaistos should support at least two agent origins:

- global agents registered as separate Git repositories;
- project-local agents stored inside a project repository.

Global agents are reusable across projects. Project-local agents are useful for repo-specific automation.

Every project should have a default simple agent available. This creates a baseline interactive experience without requiring users to design an agent topology first.

## Agent Registration

An agent should be registerable from a Git repository.

An agent repository can include a manifest that declares:

- agent name and identity;
- supported actions;
- supported transports;
- optional custom UI;
- runtime requirements;
- required tools;
- required secret references;
- produced asset types;
- project hooks;
- default policy requests;
- test or verification commands.

Example shape:

```txt
agent.toml
src/
ui/
runtime/
README.md
```

The manifest is descriptive. It requests capabilities; it does not grant them.

## Assignment To Projects

"Assigned to a project" is an ergonomic product phrase, but the underlying model should keep separate bindings.

Distinct relationships include:

- agent registered in Hephaistos;
- agent available to a project;
- agent active for a project;
- agent allowed to read the repo;
- agent allowed to write the repo;
- agent allowed to use a runtime;
- agent allowed to use snapshots;
- agent allowed to read or create assets;
- agent allowed to request secrets;
- agent exposed through a transport;
- agent allowed to serve a custom UI.

These can be configured through a single command or UI flow, but the control plane should store explicit bindings.

Candidate command shape:

```txt
hephaistos agent register git@example.com:agents/reviewer.git
hephaistos project agent add my-repo reviewer --policy reviewer-policy
hephaistos transport expose telegram my-repo reviewer
```

Conceptual binding:

```txt
AgentRef + ProjectRef + PolicyRef + RuntimeProfile + TransportBinding
```

## Policy As Code

Policy should be code or code-like, preferably versioned in a dedicated Git repository.

Policy owns decisions such as:

- which users can invoke which agents;
- which transports can reach which agents;
- which agents can read or write which repositories;
- which branches are protected;
- which agents can use which secrets;
- which agents can create snapshots;
- which agents can delete assets;
- which agents can access VM-local services;
- which actions require human confirmation.

Layer 1 must evaluate policy deterministically. Policy as code should not mean policy by LLM judgment.

Possible policy substrates:

- declarative ACL and capability files;
- Cedar;
- Rego/OPA;
- Starlark;
- Rhai;
- a constrained TypeScript runner;
- TOML/YAML compiled into the same policy model.

The first implementation can start with simple ACL/capability policies while preserving the Git-backed policy repository model.

## Conversations

Agents participate in conversations through transports.

A conversation should carry:

- user identity;
- transport identity;
- project or repo context;
- agent identity;
- policy context;
- message history metadata;
- attached assets;
- requested actions;
- resulting runs, commits, snapshots, or assets.

The conversation is not itself the source of authority. Layer 1 policy decides what the agent and user can do.

## Custom Agent UI

An agent may provide a custom UI.

The UI should not bypass Layer 1. It should receive scoped access through the control-plane API.

```txt
custom UI -> scoped API token -> policy enforcement -> Layer 1 API
```

This allows agent-specific interfaces while preserving the same permissions, audit, secrets, assets, snapshots, and runtime boundaries as CLI or Telegram access.

## Project-Local Agents

A project may define its own agents.

Project-local agents should be convenient, but not implicitly trusted with all capabilities.

Default posture:

- can read project files if enabled for the project;
- cannot access secrets unless granted;
- cannot mutate protected branches unless granted;
- cannot expose transport endpoints unless granted;
- cannot deploy VM-local services unless granted;
- cannot delete snapshots or assets unless granted.

This keeps local automation powerful without making every repository a control-plane extension.

## Agent Deployment

Deploying an agent to a project means creating bindings, not copying magic into the project.

A deployment can include:

- agent source ref;
- project ref;
- policy ref;
- runtime profile;
- transport bindings;
- UI bindings;
- secret bindings;
- asset permissions;
- hooks;
- schedule bindings;
- health checks.

This makes agent deployments inspectable, versionable, and reversible.

