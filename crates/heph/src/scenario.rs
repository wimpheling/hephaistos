use crate::app::Layer1;
use crate::db::Event;
use anyhow::{bail, ensure};

#[derive(Debug, Clone)]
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
