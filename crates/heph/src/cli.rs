use crate::Layer1;
use crate::proto::hephaistos::v1 as pb;
use crate::rpc_client::{ExplainRequest, Layer1RpcClient, action_kind, selector};
use crate::scenario;
use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "heph")]
#[command(about = "Hephaistos Layer 1 POC CLI")]
pub struct Cli {
    #[arg(long, env = "HEPH_DB", default_value = "heph.sqlite")]
    db: PathBuf,

    #[arg(long, env = "HEPH_ENDPOINT", default_value = "http://127.0.0.1:8080")]
    endpoint: String,

    #[arg(long = "as")]
    actor: Option<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    User {
        #[command(subcommand)]
        command: UserCommand,
    },
    Project {
        #[command(subcommand)]
        command: ProjectCommand,
    },
    Repo {
        #[command(subcommand)]
        command: RepoCommand,
    },
    Agent {
        #[command(subcommand)]
        command: AgentCommand,
    },
    Provider {
        #[command(subcommand)]
        command: ProviderCommand,
    },
    Runtime {
        #[command(subcommand)]
        command: RuntimeCommand,
    },
    Bind(BindArgs),
    Policy {
        #[command(subcommand)]
        command: PolicyCommand,
    },
    Action {
        #[command(subcommand)]
        command: ActionCommand,
    },
    Audit {
        #[command(subcommand)]
        command: AuditCommand,
    },
    Scenario {
        #[command(subcommand)]
        command: ScenarioCommand,
    },
    Contract {
        #[command(subcommand)]
        command: ContractCommand,
    },
    Serve {
        #[arg(long, default_value = "127.0.0.1:8080")]
        addr: String,
    },
}

#[derive(Debug, Subcommand)]
enum UserCommand {
    Create { name: String },
}

#[derive(Debug, Subcommand)]
enum ProjectCommand {
    Create { name: String },
}

#[derive(Debug, Subcommand)]
enum RepoCommand {
    Register {
        project: String,
        name: String,
        path: String,
    },
}

#[derive(Debug, Subcommand)]
enum AgentCommand {
    Register {
        name: String,
    },
    Definition {
        #[command(subcommand)]
        command: AgentDefinitionCommand,
    },
    Instance {
        #[command(subcommand)]
        command: AgentInstanceCommand,
    },
}

#[derive(Debug, Subcommand)]
enum AgentDefinitionCommand {
    Register {
        project: String,
        repository: String,
        #[arg(long, default_value = "HEAD")]
        source_ref: String,
        #[arg(long, default_value = "agent.toml")]
        manifest_path: String,
    },
}

#[derive(Debug, Subcommand)]
enum AgentInstanceCommand {
    Create {
        project: String,
        repository: String,
        definition: String,
        revision: String,
        name: String,
        #[arg(long, default_value = "{}")]
        config_json: String,
    },
    Upgrade {
        project: String,
        repository: String,
        instance: String,
        target_revision: String,
    },
    Delete {
        project: String,
        instance: String,
    },
}

#[derive(Debug, Subcommand)]
enum ProviderCommand {
    Register {
        name: String,
        kind: String,
        #[arg(long, default_value = "")]
        plugin_ref: String,
        #[arg(long = "capability")]
        capabilities: Vec<String>,
    },
    Create {
        project: String,
        definition: String,
        name: String,
        #[arg(long, default_value = "{}")]
        config_json: String,
        #[arg(long = "secret-ref")]
        secret_refs: Vec<String>,
        #[arg(long, default_value = "exclusive")]
        ownership: String,
        #[arg(long)]
        destroy_with_owner: bool,
    },
    Attach {
        project: String,
        agent_instance: String,
        provider_instance: String,
        surface_name: String,
        #[arg(long = "capability")]
        capabilities: Vec<String>,
    },
    Delete {
        project: String,
        provider_instance: String,
    },
}

#[derive(Debug, Subcommand)]
enum RuntimeCommand {
    Start {
        project: String,
        agent_instance: String,
    },
    Stop {
        project: String,
        runtime_instance: String,
    },
}

#[derive(Debug, Args)]
struct BindArgs {
    subject_kind: String,
    subject: String,
    relation: String,
    object_kind: String,
    object: String,
}

#[derive(Debug, Subcommand)]
enum PolicyCommand {
    Attach { name: String, path: PathBuf },
    Explain(PolicyExplainArgs),
}

#[derive(Debug, Args)]
struct PolicyExplainArgs {
    action: String,
    #[arg(long)]
    principal_kind: String,
    #[arg(long)]
    principal: String,
    #[arg(long)]
    resource_kind: String,
    #[arg(long)]
    resource: String,
    #[arg(long, default_value = "")]
    project: String,
    #[arg(long, default_value = "")]
    branch: String,
}

#[derive(Debug, Subcommand)]
enum ActionCommand {
    Execute(ExecuteArgs),
}

#[derive(Debug, Args)]
struct ExecuteArgs {
    action_name: String,
    #[arg(long)]
    project: String,
    #[arg(long)]
    repo: String,
    #[arg(long)]
    agent: String,
    #[arg(long)]
    branch: String,
    #[arg(long, default_value = "")]
    message: String,
}

#[derive(Debug, Subcommand)]
enum AuditCommand {
    List {
        #[arg(long)]
        project: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
enum ScenarioCommand {
    List,
    Run { name: String },
    RunLocal { name: String },
}

#[derive(Debug, Subcommand)]
enum ContractCommand {
    Check {
        #[arg(default_value = "contracts")]
        path: PathBuf,
    },
}

pub async fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::User {
            command: UserCommand::Create { name },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let response = client.create_user(name).await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Project {
            command: ProjectCommand::Create { name },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client.create_project(actor, name).await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Repo {
            command:
                RepoCommand::Register {
                    project,
                    name,
                    path,
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .register_repository(actor, project, name, path)
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Agent {
            command: AgentCommand::Register { name },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client.register_agent(actor, name).await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Agent {
            command:
                AgentCommand::Definition {
                    command:
                        AgentDefinitionCommand::Register {
                            project,
                            repository,
                            source_ref,
                            manifest_path,
                        },
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .register_agent_definition(actor, project, repository, source_ref, manifest_path)
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Agent {
            command:
                AgentCommand::Instance {
                    command:
                        AgentInstanceCommand::Create {
                            project,
                            repository,
                            definition,
                            revision,
                            name,
                            config_json,
                        },
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .create_agent_instance(
                    actor,
                    project,
                    repository,
                    definition,
                    revision,
                    name,
                    config_json,
                )
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Agent {
            command:
                AgentCommand::Instance {
                    command:
                        AgentInstanceCommand::Upgrade {
                            project,
                            repository,
                            instance,
                            target_revision,
                        },
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .upgrade_agent_instance(actor, project, repository, instance, target_revision)
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Agent {
            command:
                AgentCommand::Instance {
                    command: AgentInstanceCommand::Delete { project, instance },
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .delete_agent_instance(actor, project, instance)
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Provider {
            command:
                ProviderCommand::Register {
                    name,
                    kind,
                    plugin_ref,
                    capabilities,
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .register_resource_provider_definition(actor, name, kind, plugin_ref, capabilities)
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Provider {
            command:
                ProviderCommand::Delete {
                    project,
                    provider_instance,
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .delete_resource_provider_instance(actor, project, provider_instance)
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Provider {
            command:
                ProviderCommand::Create {
                    project,
                    definition,
                    name,
                    config_json,
                    secret_refs,
                    ownership,
                    destroy_with_owner,
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .create_resource_provider_instance(
                    actor,
                    project,
                    definition,
                    name,
                    config_json,
                    secret_refs,
                    ownership,
                    destroy_with_owner,
                )
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Provider {
            command:
                ProviderCommand::Attach {
                    project,
                    agent_instance,
                    provider_instance,
                    surface_name,
                    capabilities,
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .attach_agent_instance_resource(
                    actor,
                    project,
                    agent_instance,
                    provider_instance,
                    surface_name,
                    capabilities,
                )
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Runtime {
            command:
                RuntimeCommand::Start {
                    project,
                    agent_instance,
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client.start_agent(actor, project, agent_instance).await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Runtime {
            command:
                RuntimeCommand::Stop {
                    project,
                    runtime_instance,
                },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .stop_runtime(actor, project, runtime_instance)
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Bind(args) => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .create_binding(
                    actor,
                    args.subject_kind,
                    args.subject,
                    args.relation,
                    args.object_kind,
                    args.object,
                )
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Policy {
            command: PolicyCommand::Attach { name, path },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let cedar = fs::read_to_string(&path)
                .with_context(|| format!("read policy file {}", path.display()))?;
            let response = client.attach_policy(actor, name, cedar).await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Policy {
            command: PolicyCommand::Explain(args),
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .explain_policy(
                    actor,
                    ExplainRequest {
                        principal_kind: args.principal_kind,
                        principal_id: args.principal,
                        action: args.action,
                        resource_kind: args.resource_kind,
                        resource_id: args.resource,
                        project_id: args.project,
                        branch: args.branch,
                    },
                )
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Action {
            command: ActionCommand::Execute(args),
        } => {
            if args.action_name != "git.commit_files" {
                bail!("unsupported POC action: {}", args.action_name);
            }
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .execute_action(
                    actor,
                    pb::ExecuteActionRequest {
                        action_kind: action_kind(&args.action_name)?,
                        project: selector(args.project),
                        repository: selector(args.repo),
                        agent: selector(args.agent),
                        branch: args.branch,
                        message: args.message,
                        ..Default::default()
                    },
                )
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Audit {
            command: AuditCommand::List { project },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let actor = rpc_actor(&client, &cli.actor).await?;
            let response = client
                .list_events(actor, project.unwrap_or_default())
                .await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Scenario {
            command: ScenarioCommand::List,
        } => {
            for name in scenario::names() {
                println!("{name}");
            }
        }
        Command::Scenario {
            command: ScenarioCommand::Run { name },
        } => {
            let client = rpc_client(&cli.endpoint)?;
            let response = client.run_scenario(name).await?;
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        Command::Scenario {
            command: ScenarioCommand::RunLocal { name },
        } => {
            let result = scenario::run_builtin(&name)?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        Command::Contract {
            command: ContractCommand::Check { path },
        } => {
            let checks = crate::contracts::check_dir(path)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&contract_checks_json(checks))?
            );
        }
        Command::Serve { addr } => {
            let app = open_app(&cli.db)?;
            crate::server::serve(&addr, app).await?;
        }
    }

    Ok(())
}

fn open_app(path: &PathBuf) -> Result<Layer1> {
    Layer1::open(path)
}

fn rpc_client(endpoint: &str) -> Result<Layer1RpcClient> {
    Layer1RpcClient::new(endpoint)
}

async fn rpc_actor(client: &Layer1RpcClient, actor: &Option<String>) -> Result<pb::Actor> {
    let actor = actor
        .as_deref()
        .context("command requires --as <user-name> for the POC")?;
    client.resolve_user_actor(actor).await
}

fn contract_checks_json(checks: Vec<crate::contracts::ContractCheck>) -> serde_json::Value {
    serde_json::json!({
        "valid": true,
        "checks": checks
            .into_iter()
            .map(|check| {
                serde_json::json!({
                    "path": check.path,
                    "name": check.name,
                    "valid": check.valid,
                })
            })
            .collect::<Vec<_>>()
    })
}
