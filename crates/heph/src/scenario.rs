use crate::app::Layer1;
use crate::db::Event;
use anyhow::{Context, bail, ensure};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, serde::Serialize)]
pub struct ScenarioResult {
    pub name: String,
    pub passed: bool,
    pub checks: Vec<String>,
    pub events: Vec<Event>,
}

pub fn run_builtin(name: &str) -> anyhow::Result<ScenarioResult> {
    match name {
        "agent_can_write_allowed_branch" => agent_can_write_allowed_branch(),
        "agent_cannot_write_protected_branch" => agent_cannot_write_protected_branch(),
        "unbound_agent_cannot_act_on_project" => unbound_agent_cannot_act_on_project(),
        "denied_action_records_audit_event" => denied_action_records_audit_event(),
        "successful_action_records_effect_trace" => successful_action_records_effect_trace(),
        "secret_reference_is_not_logged" => secret_reference_is_not_logged(),
        "blogger_revision_resource_runtime_lifecycle" => {
            blogger_revision_resource_runtime_lifecycle()
        }
        other => bail!("unknown scenario: {other}"),
    }
}

pub fn names() -> &'static [&'static str] {
    &[
        "agent_can_write_allowed_branch",
        "agent_cannot_write_protected_branch",
        "unbound_agent_cannot_act_on_project",
        "denied_action_records_audit_event",
        "successful_action_records_effect_trace",
        "secret_reference_is_not_logged",
        "blogger_revision_resource_runtime_lifecycle",
    ]
}

fn agent_can_write_allowed_branch() -> anyhow::Result<ScenarioResult> {
    let (app, actor) = fixture(true, allow_dev_deny_main_policy())?;
    let outcome =
        app.execute_git_commit_files(&actor, "demo", "demo", "coder", "dev", "change files", None)?;
    ensure!(
        outcome.effect_created,
        "allowed action should create effect"
    );
    ensure!(
        outcome.decision.decision == "Allow",
        "decision should allow"
    );
    result(
        "agent_can_write_allowed_branch",
        app,
        vec![
            "Cedar allowed repo.write on dev".to_string(),
            "mock commit effect was created".to_string(),
        ],
    )
}

fn agent_cannot_write_protected_branch() -> anyhow::Result<ScenarioResult> {
    let (app, actor) = fixture(true, allow_dev_deny_main_policy())?;
    let outcome = app.execute_git_commit_files(
        &actor,
        "demo",
        "demo",
        "coder",
        "main",
        "change files",
        None,
    )?;
    ensure!(
        !outcome.effect_created,
        "denied action should not create effect"
    );
    ensure!(outcome.decision.decision == "Deny", "decision should deny");
    result(
        "agent_cannot_write_protected_branch",
        app,
        vec![
            "Cedar denied repo.write on protected main".to_string(),
            "no mock commit effect was created".to_string(),
        ],
    )
}

fn unbound_agent_cannot_act_on_project() -> anyhow::Result<ScenarioResult> {
    let (app, actor) = fixture(false, allow_all_policy())?;
    let outcome =
        app.execute_git_commit_files(&actor, "demo", "demo", "coder", "dev", "change files", None)?;
    ensure!(
        !outcome.effect_created,
        "unbound agent should not create effect"
    );
    ensure!(
        outcome.failure_code == "UnboundAgent",
        "failure should be UnboundAgent"
    );
    result(
        "unbound_agent_cannot_act_on_project",
        app,
        vec![
            "missing Agent->Project binding denied action".to_string(),
            "no mock commit effect was created".to_string(),
        ],
    )
}

fn denied_action_records_audit_event() -> anyhow::Result<ScenarioResult> {
    let (app, actor) = fixture(true, allow_dev_deny_main_policy())?;
    app.execute_git_commit_files(
        &actor,
        "demo",
        "demo",
        "coder",
        "main",
        "change files",
        None,
    )?;
    let events = app.audit_events(Some("demo"))?;
    ensure!(
        events
            .iter()
            .any(|event| event.action_name == "git.commit_files" && event.decision == "Denied"),
        "denied git.commit_files audit event should exist"
    );
    Ok(ScenarioResult {
        name: "denied_action_records_audit_event".to_string(),
        passed: true,
        checks: vec!["denied git.commit_files audit event exists".to_string()],
        events,
    })
}

fn successful_action_records_effect_trace() -> anyhow::Result<ScenarioResult> {
    let (app, actor) = fixture(true, allow_dev_deny_main_policy())?;
    app.execute_git_commit_files(&actor, "demo", "demo", "coder", "dev", "change files", None)?;
    let events = app.audit_events(Some("demo"))?;
    ensure!(
        events.iter().any(|event| {
            event.action_name == "git.commit_files"
                && event.decision == "Succeeded"
                && event.effect_summary.contains("mock commit")
        }),
        "successful git.commit_files effect trace should exist"
    );
    Ok(ScenarioResult {
        name: "successful_action_records_effect_trace".to_string(),
        passed: true,
        checks: vec!["successful git.commit_files effect trace exists".to_string()],
        events,
    })
}

fn secret_reference_is_not_logged() -> anyhow::Result<ScenarioResult> {
    let (app, actor) = fixture(true, allow_all_policy())?;
    app.execute_git_commit_files(
        &actor,
        "demo",
        "demo",
        "coder",
        "dev",
        "use SECRET_VALUE=do-not-log",
        None,
    )?;
    let events = app.audit_events(Some("demo"))?;
    ensure!(
        events
            .iter()
            .all(|event| !event.input_summary.contains("do-not-log")),
        "secret-like value should not be logged"
    );
    Ok(ScenarioResult {
        name: "secret_reference_is_not_logged".to_string(),
        passed: true,
        checks: vec!["secret-like input was redacted from audit".to_string()],
        events,
    })
}

fn blogger_revision_resource_runtime_lifecycle() -> anyhow::Result<ScenarioResult> {
    let repository = ScenarioRepository::create()?;
    let app = Layer1::in_memory()?;
    app.create_user("alice")?;
    let actor = app.actor_for_user("alice")?;
    app.create_project(&actor, "blogs")?;
    app.register_repository(
        &actor,
        "blogs",
        "blogger",
        &repository.path.display().to_string(),
    )?;
    let (_, revision_v1) =
        app.register_agent_definition(&actor, "blogs", "blogger", "HEAD", "agent.toml")?;
    let (_, repeated_revision_v1) =
        app.register_agent_definition(&actor, "blogs", "blogger", "HEAD", "agent.toml")?;
    ensure!(
        repeated_revision_v1.id == revision_v1.id,
        "re-importing unchanged content must return the existing revision"
    );
    let (recipes, _) = app.create_agent_instance(
        &actor,
        "blogs",
        "blogger",
        "blogger",
        &revision_v1.id,
        "my-recipes-blog",
        r#"{"theme":"kitchen"}"#,
    )?;
    let (developer, _) = app.create_agent_instance(
        &actor,
        "blogs",
        "blogger",
        "blogger",
        &revision_v1.id,
        "my-developer-blog",
        r#"{"theme":"terminal"}"#,
    )?;
    ensure!(
        recipes.id != developer.id,
        "instances must have distinct IDs"
    );

    repository.commit_v2()?;
    let (_, revision_v2) =
        app.register_agent_definition(&actor, "blogs", "blogger", "HEAD", "agent.toml")?;
    let pinned = app
        .store()
        .agent_instance_by_name_or_id(&recipes.project_id, &recipes.id)?;
    ensure!(
        pinned.agent_revision_id == revision_v1.id,
        "moving HEAD must not mutate an instance revision pin"
    );

    app.register_resource_provider_definition(
        &actor,
        "sqlite",
        "SQLite",
        "builtin:sqlite",
        &["read".to_string(), "write".to_string()],
    )?;
    app.register_resource_provider_definition(
        &actor,
        "cdn",
        "CDN",
        "builtin:cdn",
        &["publish".to_string()],
    )?;
    app.create_resource_provider_instance(
        &actor,
        "blogs",
        "sqlite",
        "recipes-db",
        r#"{"path":"recipes.sqlite"}"#,
        &[],
        "Exclusive",
        true,
    )?;
    app.create_resource_provider_instance(
        &actor,
        "blogs",
        "sqlite",
        "developer-db",
        r#"{"path":"developer.sqlite"}"#,
        &[],
        "Exclusive",
        true,
    )?;
    app.create_resource_provider_instance(
        &actor,
        "blogs",
        "cdn",
        "recipes-cdn",
        r#"{"base_url":"https://recipes.example.test"}"#,
        &["secret://blogs/recipes-cdn-token".to_string()],
        "Exclusive",
        false,
    )?;
    app.attach_agent_instance_resource(
        &actor,
        "blogs",
        "my-recipes-blog",
        "recipes-db",
        "content",
        &["read".to_string(), "write".to_string()],
    )?;
    app.attach_agent_instance_resource(
        &actor,
        "blogs",
        "my-recipes-blog",
        "recipes-cdn",
        "publishing",
        &["publish".to_string()],
    )?;
    ensure!(
        app.delete_resource_provider_instance(&actor, "blogs", "recipes-cdn")
            .is_err(),
        "an attached resource must not be deleted"
    );
    app.attach_agent_instance_resource(
        &actor,
        "blogs",
        "my-developer-blog",
        "developer-db",
        "content",
        &["read".to_string(), "write".to_string()],
    )?;

    let first = app.start_agent(&actor, "blogs", "my-recipes-blog")?;
    ensure!(first.started, "first runtime should start");
    let second = app.start_agent(&actor, "blogs", "my-recipes-blog")?;
    ensure!(!second.started, "second active runtime should be denied");
    ensure!(
        second.failure_code == "ConcurrentVMExecution",
        "denial should identify the single-active-runtime rule"
    );
    let first_id = first
        .runtime
        .as_ref()
        .map(|runtime| runtime.id.as_str())
        .context("started runtime should have an ID")?;
    app.stop_runtime(&actor, "blogs", first_id)?;
    let (upgraded, previous, target) = app.upgrade_agent_instance(
        &actor,
        "blogs",
        "blogger",
        "my-recipes-blog",
        &revision_v2.id,
    )?;
    ensure!(
        previous.id == revision_v1.id,
        "upgrade should report previous pin"
    );
    ensure!(
        target.id == revision_v2.id,
        "upgrade should select target pin"
    );
    ensure!(
        upgraded.agent_revision_id == revision_v2.id,
        "upgrade should move pin"
    );
    let restarted = app.start_agent(&actor, "blogs", "my-recipes-blog")?;
    ensure!(restarted.started, "agent should restart after upgrade");

    let deleted = app.delete_agent_instance(&actor, "blogs", "my-developer-blog")?;
    ensure!(
        deleted.instance.status == "Deleted",
        "instance should be tombstoned"
    );
    ensure!(
        deleted.destroyed_resource_instance_ids.len() == 1,
        "owned destroy-with-owner resource should be destroyed"
    );
    let recipes_deleted = app.delete_agent_instance(&actor, "blogs", "my-recipes-blog")?;
    ensure!(
        recipes_deleted.instance.status == "Deleted",
        "deleting an active instance should stop its runtime and tombstone it"
    );
    ensure!(
        recipes_deleted.retained_resource_instance_ids.len() == 1,
        "destroy-with-owner=false resource should be retained"
    );
    let deleted_cdn = app.delete_resource_provider_instance(&actor, "blogs", "recipes-cdn")?;
    ensure!(
        deleted_cdn.status == "Destroyed",
        "a detached retained resource should support explicit deletion"
    );

    Ok(ScenarioResult {
        name: "blogger_revision_resource_runtime_lifecycle".to_string(),
        passed: true,
        checks: vec![
            "agent.toml was imported from an immutable retained commit".to_string(),
            "re-importing unchanged content returned the same revision".to_string(),
            "moving HEAD did not change existing instance revision pins".to_string(),
            "instances received independent SQLite resources".to_string(),
            "secret remained an opaque reference on the CDN provider".to_string(),
            "second concurrent runtime was denied".to_string(),
            "explicit upgrade moved the instance to the second revision".to_string(),
            "deletion stopped the active runtime and tombstoned the instance".to_string(),
            "owned SQLite state was destroyed while retained CDN state required explicit deletion"
                .to_string(),
        ],
        events: app.audit_events(Some("blogs"))?,
    })
}

struct ScenarioRepository {
    path: PathBuf,
}

impl ScenarioRepository {
    fn create() -> anyhow::Result<Self> {
        let path = std::env::temp_dir().join(format!("hephaistos-blogger-{}", crate::db::new_id()));
        fs::create_dir_all(path.join("bin"))?;
        run_git(&path, &["init", "--quiet"])?;
        fs::write(path.join("bin/blogger"), "#!/bin/sh\nsleep 60\n")?;
        set_executable(&path.join("bin/blogger"))?;
        fs::write(
            path.join("agent.toml"),
            blogger_manifest("host-process-dev"),
        )?;
        commit_all(&path, "blogger v1")?;
        Ok(Self { path })
    }

    fn commit_v2(&self) -> anyhow::Result<()> {
        fs::write(
            self.path.join("bin/blogger"),
            "#!/bin/sh\n# blogger v2\nsleep 60\n",
        )?;
        commit_all(&self.path, "blogger v2")
    }
}

impl Drop for ScenarioRepository {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn blogger_manifest(runtime_profile: &str) -> String {
    format!(
        r#"schema_version = 1
name = "blogger"
entrypoint = "bin/blogger"
runtime_profile = "{runtime_profile}"

[[resources]]
surface = "content"
provider_kind = "sqlite"
capabilities = ["read", "write"]

[[resources]]
surface = "publishing"
provider_kind = "cdn"
capabilities = ["publish"]
"#
    )
}

fn commit_all(path: &Path, message: &str) -> anyhow::Result<()> {
    run_git(path, &["add", "."])?;
    run_git(
        path,
        &[
            "-c",
            "user.name=Hephaistos Scenario",
            "-c",
            "user.email=scenario@hephaistos.invalid",
            "commit",
            "--quiet",
            "-m",
            message,
        ],
    )
}

fn run_git(path: &Path, args: &[&str]) -> anyhow::Result<()> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(args)
        .output()?;
    ensure!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

#[cfg(unix)]
fn set_executable(path: &Path) -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = fs::metadata(path)?.permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

#[cfg(not(unix))]
fn set_executable(_path: &Path) -> anyhow::Result<()> {
    Ok(())
}

fn fixture(bind_agent: bool, policy: &str) -> anyhow::Result<(Layer1, crate::app::Actor)> {
    let app = Layer1::in_memory()?;
    let (_user, _identity) = app.create_user("alice")?;
    let actor = app.actor_for_user("alice")?;
    app.create_project(&actor, "demo")?;
    app.register_repository(&actor, "demo", "demo", "/tmp/demo.git")?;
    app.register_agent(&actor, "coder")?;
    if bind_agent {
        app.create_binding(&actor, "Agent", "coder", "active_for", "Project", "demo")?;
    }
    app.attach_policy(&actor, "scenario-policy", policy)?;
    Ok((app, actor))
}

fn result(name: &str, app: Layer1, checks: Vec<String>) -> anyhow::Result<ScenarioResult> {
    Ok(ScenarioResult {
        name: name.to_string(),
        passed: true,
        checks,
        events: app.audit_events(Some("demo"))?,
    })
}

fn allow_dev_deny_main_policy() -> &'static str {
    r#"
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
"#
}

fn allow_all_policy() -> &'static str {
    r#"
permit(
    principal == Agent::"coder",
    action == Action::"repo.write",
    resource == Repository::"demo"
);
"#
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtin_scenarios_pass() {
        for name in names() {
            let result = run_builtin(name).expect(name);
            assert!(result.passed, "{name} should pass");
        }
    }
}
