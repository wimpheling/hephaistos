use crate::proto::hephaistos::v1::ScenarioContract;
use crate::scenario;
use anyhow::{Context, ensure};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ContractCheck {
    pub path: PathBuf,
    pub name: String,
    pub valid: bool,
}

pub fn check_dir(path: impl AsRef<Path>) -> anyhow::Result<Vec<ContractCheck>> {
    let path = path.as_ref();
    let scenario_dir = path.join("scenarios");
    let mut checks = Vec::new();

    for entry in fs::read_dir(&scenario_dir)
        .with_context(|| format!("read contract directory {}", scenario_dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let raw = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        let contract: ScenarioContract =
            serde_json::from_str(&raw).with_context(|| format!("parse {}", path.display()))?;
        validate_scenario_contract(&contract)
            .with_context(|| format!("validate {}", path.display()))?;
        checks.push(ContractCheck {
            path,
            name: contract.name,
            valid: true,
        });
    }

    ensure!(
        !checks.is_empty(),
        "no JSON scenario contracts found in {}",
        scenario_dir.display()
    );
    Ok(checks)
}

fn validate_scenario_contract(contract: &ScenarioContract) -> anyhow::Result<()> {
    ensure!(!contract.name.is_empty(), "scenario name is required");
    ensure!(
        scenario::names().contains(&contract.name.as_str()),
        "scenario {} is not implemented",
        contract.name
    );
    ensure!(
        !contract.steps.is_empty(),
        "scenario {} must define steps",
        contract.name
    );
    ensure!(
        !contract.expectations.is_empty(),
        "scenario {} must define expectations",
        contract.name
    );

    for step in &contract.steps {
        let action = step.split_whitespace().next().unwrap_or_default();
        ensure!(
            known_contract_action(action),
            "unknown contract action {action:?} in scenario {}",
            contract.name
        );
    }
    Ok(())
}

fn known_contract_action(action: &str) -> bool {
    matches!(
        action,
        "identity.create_user"
            | "project.create"
            | "repo.register"
            | "agent.register"
            | "binding.create"
            | "policy.attach"
            | "action.execute"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_contracts_validate() {
        let checks = check_dir("../../contracts").expect("contracts validate");
        assert!(
            checks
                .iter()
                .any(|check| check.name == "agent_cannot_write_protected_branch")
        );
    }
}
