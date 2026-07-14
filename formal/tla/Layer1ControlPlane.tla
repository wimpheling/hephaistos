---- MODULE Layer1ControlPlane ----
EXTENDS Naturals, FiniteSets, Sequences

CONSTANTS Agents, Projects, Branches

VARIABLES bindings, revoked, decisions, effects, audits

Binding(a, p) == <<a, p>>
Decision(a, p, b, d) == [agent |-> a, project |-> p, branch |-> b, decision |-> d]
Effect(a, p, b, i) == [agent |-> a, project |-> p, branch |-> b, decision_index |-> i]
Audit(a, p, b, d, i) == [agent |-> a, project |-> p, branch |-> b, decision |-> d, decision_index |-> i]

Init ==
  /\ bindings = {}
  /\ revoked = {}
  /\ decisions = <<>>
  /\ effects = {}
  /\ audits = <<>>

Bind(a, p) ==
  /\ bindings' = bindings \cup {Binding(a, p)}
  /\ revoked' = revoked \ {Binding(a, p)}
  /\ decisions' = decisions
  /\ effects' = effects
  /\ audits' = audits

Revoke(a, p) ==
  /\ revoked' = revoked \cup {Binding(a, p)}
  /\ bindings' = bindings \ {Binding(a, p)}
  /\ decisions' = decisions
  /\ effects' = effects
  /\ audits' = audits

Allow(a, p, b) ==
  /\ Binding(a, p) \in bindings
  /\ Binding(a, p) \notin revoked
  /\ decisions' = Append(decisions, Decision(a, p, b, "Allow"))
  /\ effects' = effects \cup {Effect(a, p, b, Len(decisions) + 1)}
  /\ audits' = Append(audits, Audit(a, p, b, "Succeeded", Len(decisions) + 1))
  /\ UNCHANGED <<bindings, revoked>>

Deny(a, p, b) ==
  /\ decisions' = Append(decisions, Decision(a, p, b, "Deny"))
  /\ effects' = effects
  /\ audits' = Append(audits, Audit(a, p, b, "Denied", Len(decisions) + 1))
  /\ UNCHANGED <<bindings, revoked>>

Next ==
  \/ \E a \in Agents, p \in Projects: Bind(a, p)
  \/ \E a \in Agents, p \in Projects: Revoke(a, p)
  \/ \E a \in Agents, p \in Projects, b \in Branches: Allow(a, p, b)
  \/ \E a \in Agents, p \in Projects, b \in Branches: Deny(a, p, b)

DeniedActionsProduceNoEffects ==
  \A d \in 1..Len(decisions):
    decisions[d].decision = "Deny" =>
      ~(\E e \in effects: e.decision_index = d)

EveryEffectHasAllowedDecision ==
  \A e \in effects:
    /\ e.decision_index \in 1..Len(decisions)
    /\ decisions[e.decision_index].agent = e.agent
    /\ decisions[e.decision_index].project = e.project
    /\ decisions[e.decision_index].branch = e.branch
    /\ decisions[e.decision_index].decision = "Allow"

EveryEffectHasAudit ==
  \A e \in effects:
    \E i \in 1..Len(audits):
      audits[i].decision_index = e.decision_index /\
      audits[i].agent = e.agent /\
      audits[i].project = e.project /\
      audits[i].branch = e.branch /\
      audits[i].decision = "Succeeded"

EveryDecisionHasAudit ==
  \A d \in 1..Len(decisions):
    \E i \in 1..Len(audits):
      audits[i].decision_index = d /\
      audits[i].agent = decisions[d].agent /\
      audits[i].project = decisions[d].project /\
      audits[i].branch = decisions[d].branch

RevokedBindingsAreNotActive ==
  \A b \in revoked:
    b \notin bindings

Spec == Init /\ [][Next]_<<bindings, revoked, decisions, effects, audits>>

StateConstraint ==
  /\ Len(decisions) <= 3
  /\ Len(audits) <= 3

====
