---- MODULE Layer1ControlPlane ----
EXTENDS Naturals, FiniteSets, Sequences

CONSTANTS Agents, AgentInstances, Runtimes, Projects, Branches,
          AgentRevisions, DefinitionOneRevisions,
          ResourceProviders, Surfaces

VARIABLES bindings, revoked, decisions, effects, audits,
          activeInstances, deletingInstances, deletedInstances,
          instancePins, instanceDefinitions, branchHeads,
          liveResources, attachments, activeRuntimes

Binding(a, p) == <<a, p>>
Decision(a, p, b, d) == [agent |-> a, project |-> p, branch |-> b, decision |-> d]
Effect(a, p, b, i) == [agent |-> a, project |-> p, branch |-> b, decision_index |-> i]
Audit(a, p, b, d, i) == [agent |-> a, project |-> p, branch |-> b, decision |-> d, decision_index |-> i]

KnownInstances == activeInstances \cup deletingInstances \cup deletedInstances
DefinitionOfRevision(r) ==
  IF r \in DefinitionOneRevisions THEN "definition-one" ELSE "definition-two"
PinnedRevision(i) ==
  CHOOSE r \in AgentRevisions: <<i, r>> \in instancePins

AuthorizationVars == <<bindings, revoked, decisions, effects, audits>>
LifecycleVars ==
  <<activeInstances, deletingInstances, deletedInstances,
    instancePins, instanceDefinitions, branchHeads,
    liveResources, attachments, activeRuntimes>>
Vars == <<AuthorizationVars, LifecycleVars>>

Init ==
  /\ bindings = {}
  /\ revoked = {}
  /\ decisions = <<>>
  /\ effects = {}
  /\ audits = <<>>
  /\ activeInstances = {}
  /\ deletingInstances = {}
  /\ deletedInstances = {}
  /\ instancePins = {}
  /\ instanceDefinitions = {}
  /\ branchHeads =
       {<<b, CHOOSE r \in AgentRevisions: TRUE>>: b \in Branches}
  /\ liveResources = ResourceProviders
  /\ attachments = {}
  /\ activeRuntimes = {}

Bind(a, p) ==
  /\ bindings' = bindings \cup {Binding(a, p)}
  /\ revoked' = revoked \ {Binding(a, p)}
  /\ UNCHANGED <<decisions, effects, audits, LifecycleVars>>

Revoke(a, p) ==
  /\ revoked' = revoked \cup {Binding(a, p)}
  /\ bindings' = bindings \ {Binding(a, p)}
  /\ UNCHANGED <<decisions, effects, audits, LifecycleVars>>

Allow(a, p, b) ==
  /\ Binding(a, p) \in bindings
  /\ Binding(a, p) \notin revoked
  /\ decisions' = Append(decisions, Decision(a, p, b, "Allow"))
  /\ effects' = effects \cup {Effect(a, p, b, Len(decisions) + 1)}
  /\ audits' = Append(audits, Audit(a, p, b, "Succeeded", Len(decisions) + 1))
  /\ UNCHANGED <<bindings, revoked, LifecycleVars>>

Deny(a, p, b) ==
  /\ decisions' = Append(decisions, Decision(a, p, b, "Deny"))
  /\ effects' = effects
  /\ audits' = Append(audits, Audit(a, p, b, "Denied", Len(decisions) + 1))
  /\ UNCHANGED <<bindings, revoked, LifecycleVars>>

CreateInstance(i, r) ==
  /\ i \notin KnownInstances
  /\ activeInstances' = activeInstances \cup {i}
  /\ instancePins' = instancePins \cup {<<i, r>>}
  /\ instanceDefinitions' =
       instanceDefinitions \cup {<<i, DefinitionOfRevision(r)>>}
  /\ UNCHANGED
       <<AuthorizationVars, deletingInstances, deletedInstances, branchHeads,
         liveResources, attachments, activeRuntimes>>

MoveBranch(b, r) ==
  /\ branchHeads' =
       {head \in branchHeads: head[1] # b} \cup {<<b, r>>}
  /\ UNCHANGED
       <<AuthorizationVars, activeInstances, deletingInstances, deletedInstances,
         instancePins, instanceDefinitions, liveResources, attachments,
         activeRuntimes>>

AttachResource(i, provider, surface) ==
  /\ i \in activeInstances
  /\ provider \in liveResources
  /\ ~(\E attachment \in attachments:
         attachment[1] = i /\ attachment[3] = surface)
  /\ attachments' = attachments \cup {<<i, provider, surface>>}
  /\ UNCHANGED
       <<AuthorizationVars, activeInstances, deletingInstances, deletedInstances,
         instancePins, instanceDefinitions, branchHeads, liveResources,
         activeRuntimes>>

StartRuntime(i, runtime) ==
  /\ i \in activeInstances
  /\ \A surface \in Surfaces:
       \E attachment \in attachments:
         attachment[1] = i /\ attachment[3] = surface
  /\ ~(\E active \in activeRuntimes: active[2] = i)
  /\ ~(\E active \in activeRuntimes: active[1] = runtime)
  /\ activeRuntimes' =
       activeRuntimes \cup {<<runtime, i, PinnedRevision(i)>>}
  /\ UNCHANGED
       <<AuthorizationVars, activeInstances, deletingInstances, deletedInstances,
         instancePins, instanceDefinitions, branchHeads, liveResources,
         attachments>>

StopRuntime(active) ==
  /\ active \in activeRuntimes
  /\ activeRuntimes' = activeRuntimes \ {active}
  /\ UNCHANGED
       <<AuthorizationVars, activeInstances, deletingInstances, deletedInstances,
         instancePins, instanceDefinitions, branchHeads, liveResources,
         attachments>>

UpgradeInstance(i, targetRevision) ==
  /\ i \in activeInstances
  /\ ~(\E active \in activeRuntimes: active[2] = i)
  /\ DefinitionOfRevision(targetRevision) =
       CHOOSE d \in {"definition-one", "definition-two"}:
         <<i, d>> \in instanceDefinitions
  /\ instancePins' =
       {pin \in instancePins: pin[1] # i} \cup {<<i, targetRevision>>}
  /\ UNCHANGED
       <<AuthorizationVars, activeInstances, deletingInstances, deletedInstances,
         instanceDefinitions, branchHeads, liveResources, attachments,
         activeRuntimes>>

BeginDeleteInstance(i) ==
  /\ i \in activeInstances
  /\ activeInstances' = activeInstances \ {i}
  /\ deletingInstances' = deletingInstances \cup {i}
  /\ UNCHANGED
       <<AuthorizationVars, deletedInstances, instancePins, instanceDefinitions,
         branchHeads, liveResources, attachments, activeRuntimes>>

DetachResource(attachment) ==
  /\ attachment \in attachments
  /\ attachment[1] \in deletingInstances
  /\ attachments' = attachments \ {attachment}
  /\ UNCHANGED
       <<AuthorizationVars, activeInstances, deletingInstances, deletedInstances,
         instancePins, instanceDefinitions, branchHeads, liveResources,
         activeRuntimes>>

DestroyResource(provider) ==
  /\ provider \in liveResources
  /\ ~(\E attachment \in attachments: attachment[2] = provider)
  /\ liveResources' = liveResources \ {provider}
  /\ UNCHANGED
       <<AuthorizationVars, activeInstances, deletingInstances, deletedInstances,
         instancePins, instanceDefinitions, branchHeads, attachments,
         activeRuntimes>>

FinalizeDeleteInstance(i) ==
  /\ i \in deletingInstances
  /\ ~(\E active \in activeRuntimes: active[2] = i)
  /\ ~(\E attachment \in attachments: attachment[1] = i)
  /\ deletingInstances' = deletingInstances \ {i}
  /\ deletedInstances' = deletedInstances \cup {i}
  /\ UNCHANGED
       <<AuthorizationVars, activeInstances, instancePins, instanceDefinitions,
         branchHeads, liveResources, attachments, activeRuntimes>>

Next ==
  \/ \E a \in Agents, p \in Projects: Bind(a, p)
  \/ \E a \in Agents, p \in Projects: Revoke(a, p)
  \/ \E a \in Agents, p \in Projects, b \in Branches: Allow(a, p, b)
  \/ \E a \in Agents, p \in Projects, b \in Branches: Deny(a, p, b)
  \/ \E i \in AgentInstances, r \in AgentRevisions: CreateInstance(i, r)
  \/ \E b \in Branches, r \in AgentRevisions: MoveBranch(b, r)
  \/ \E i \in AgentInstances, provider \in ResourceProviders,
        surface \in Surfaces: AttachResource(i, provider, surface)
  \/ \E i \in AgentInstances, runtime \in Runtimes: StartRuntime(i, runtime)
  \/ \E active \in activeRuntimes: StopRuntime(active)
  \/ \E i \in AgentInstances, r \in AgentRevisions: UpgradeInstance(i, r)
  \/ \E i \in AgentInstances: BeginDeleteInstance(i)
  \/ \E attachment \in attachments: DetachResource(attachment)
  \/ \E provider \in ResourceProviders: DestroyResource(provider)
  \/ \E i \in AgentInstances: FinalizeDeleteInstance(i)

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
  \A b \in revoked: b \notin bindings

KnownInstanceHasOneImmutableRevision ==
  \A i \in KnownInstances:
    \E r \in AgentRevisions:
      /\ <<i, r>> \in instancePins
      /\ \A other \in AgentRevisions:
           <<i, other>> \in instancePins => other = r

InstanceDefinitionIsStable ==
  \A pin \in instancePins:
    <<pin[1], DefinitionOfRevision(pin[2])>> \in instanceDefinitions

OneActiveRuntimePerAgentInstance ==
  \A first \in activeRuntimes, second \in activeRuntimes:
    first[2] = second[2] => first = second

RuntimeUsesPinnedRevision ==
  \A active \in activeRuntimes:
    <<active[2], active[3]>> \in instancePins

AttachmentUsesLiveResource ==
  \A attachment \in attachments: attachment[2] \in liveResources

OneResourcePerInstanceSurface ==
  \A first \in attachments, second \in attachments:
    first[1] = second[1] /\ first[3] = second[3] => first = second

DeletedInstanceHasNoLiveDependencies ==
  \A i \in deletedInstances:
    /\ ~(\E active \in activeRuntimes: active[2] = i)
    /\ ~(\E attachment \in attachments: attachment[1] = i)

BranchHasOneRevision ==
  \A b \in Branches:
    \E r \in AgentRevisions:
      /\ <<b, r>> \in branchHeads
      /\ \A other \in AgentRevisions:
           <<b, other>> \in branchHeads => other = r

Spec == Init /\ [][Next]_Vars

StateConstraint ==
  /\ Len(decisions) <= 2
  /\ Len(audits) <= 2

====
