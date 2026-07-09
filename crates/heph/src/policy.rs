use crate::db::{PolicyDecisionRecord, PolicyRecord, Store, new_id};
use cedar_policy::{
    Authorizer, Context, Decision, Entities, EntityUid, PolicySet, Request, RestrictedExpression,
};
use std::str::FromStr;

#[derive(Debug, Clone)]
pub struct PolicyRequest {
    pub principal_kind: String,
    pub principal_id: String,
    pub action: String,
    pub resource_kind: String,
    pub resource_id: String,
    pub project_id: String,
    pub branch: String,
}

pub fn evaluate(store: &Store, request: PolicyRequest) -> anyhow::Result<PolicyDecisionRecord> {
    let policies = store.policies()?;
    let policy_src = policies
        .iter()
        .map(|policy| policy.cedar.as_str())
        .collect::<Vec<_>>()
        .join("\n");

    let policy_ref = policy_ref(&policies);
    let decision = if policy_src.trim().is_empty() {
        PolicyDecisionRecord {
            id: new_id(),
            principal_kind: request.principal_kind,
            principal_id: request.principal_id,
            action: request.action,
            resource_kind: request.resource_kind,
            resource_id: request.resource_id,
            decision: "Deny".to_string(),
            policy_ref,
            reason: "no policies attached".to_string(),
        }
    } else {
        let policy_set = PolicySet::from_str(&policy_src)?;
        let principal = entity_uid(&request.principal_kind, &request.principal_id)?;
        let action = entity_uid("Action", &request.action)?;
        let resource = entity_uid(&request.resource_kind, &request.resource_id)?;
        let context = Context::from_pairs([
            (
                "project".to_string(),
                RestrictedExpression::from_str(&format!("{:?}", request.project_id))?,
            ),
            (
                "branch".to_string(),
                RestrictedExpression::from_str(&format!("{:?}", request.branch))?,
            ),
        ])?;
        let cedar_request = Request::new(principal, action, resource, context, None)?;
        let response =
            Authorizer::new().is_authorized(&cedar_request, &policy_set, &Entities::empty());
        let decision_text = match response.decision() {
            Decision::Allow => "Allow",
            Decision::Deny => "Deny",
        };
        let reasons = response
            .diagnostics()
            .reason()
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        let errors = response
            .diagnostics()
            .errors()
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        let reason = if !errors.is_empty() {
            format!("errors: {}", errors.join("; "))
        } else if reasons.is_empty() {
            "implicit deny".to_string()
        } else {
            reasons.join(",")
        };

        PolicyDecisionRecord {
            id: new_id(),
            principal_kind: request.principal_kind,
            principal_id: request.principal_id,
            action: request.action,
            resource_kind: request.resource_kind,
            resource_id: request.resource_id,
            decision: decision_text.to_string(),
            policy_ref,
            reason,
        }
    };

    store.insert_policy_decision(&decision)?;
    Ok(decision)
}

pub fn validate_policy(cedar: &str) -> anyhow::Result<()> {
    let _: PolicySet = cedar.parse()?;
    Ok(())
}

fn entity_uid(kind: &str, id: &str) -> anyhow::Result<EntityUid> {
    EntityUid::from_str(&format!("{kind}::{id:?}")).map_err(Into::into)
}

fn policy_ref(policies: &[PolicyRecord]) -> String {
    if policies.is_empty() {
        "none".to_string()
    } else {
        policies
            .iter()
            .map(|policy| policy.name.as_str())
            .collect::<Vec<_>>()
            .join(",")
    }
}
