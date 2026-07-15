#!/usr/bin/env python3
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MAP = ROOT / "verification" / "invariants.toml"
TLA = ROOT / "formal" / "tla" / "Layer1ControlPlane.tla"
TLA_CFG = ROOT / "formal" / "tla" / "Layer1ControlPlane.cfg"
KANI_SRC = ROOT / "crates" / "heph-rules" / "src"
SCENARIO_SRC = ROOT / "crates" / "heph" / "src" / "scenario.rs"
WORKFLOWS = ROOT / "verification" / "workflows.toml"


def main() -> int:
    data = tomllib.loads(MAP.read_text())
    invariants = data.get("invariant", [])
    errors: list[str] = []

    if not invariants:
        errors.append("verification/invariants.toml does not define any [[invariant]] entries")

    ids = [entry.get("id", "") for entry in invariants]
    for duplicate in sorted({value for value in ids if ids.count(value) > 1}):
        errors.append(f"duplicate invariant id: {duplicate}")

    tla_text = TLA.read_text()
    cfg_invariants = set(configured_tla_invariants(TLA_CFG.read_text()))
    mapped_tla = {entry.get("tla", "") for entry in invariants}

    for name in sorted(cfg_invariants - mapped_tla):
        errors.append(f"TLA invariant {name} is configured but not mapped")

    for entry in invariants:
        invariant_id = required(entry, "id", errors)
        tla = required(entry, "tla", errors)
        status = entry.get("status", "active")

        if tla and not re.search(rf"(?m)^{re.escape(tla)}\s*==", tla_text):
            errors.append(f"{invariant_id}: TLA invariant {tla} is not defined")
        if tla and tla not in cfg_invariants:
            errors.append(f"{invariant_id}: TLA invariant {tla} is not listed in Layer1ControlPlane.cfg")

        if status == "model_only":
            continue
        if status != "active":
            errors.append(f"{invariant_id}: unsupported status {status!r}")
            continue

        kani = required(entry, "kani", errors)
        scenarios = entry.get("scenarios", [])
        if not isinstance(scenarios, list) or not scenarios:
            errors.append(f"{invariant_id}: active invariant must map at least one scenario")

        if kani and not symbol_exists(KANI_SRC, kani):
            errors.append(f"{invariant_id}: Kani proof {kani} is not defined")

        for scenario in scenarios:
            if not isinstance(scenario, str):
                errors.append(f"{invariant_id}: scenario names must be strings")
            elif scenario not in scenario_names():
                errors.append(f"{invariant_id}: scenario {scenario} is not registered")

    if WORKFLOWS.exists():
        workflow_data = tomllib.loads(WORKFLOWS.read_text())
        workflows = workflow_data.get("workflow", [])
        invariant_ids = {entry.get("id", "") for entry in invariants}
        workflow_ids = [entry.get("id", "") for entry in workflows]

        if not workflows:
            errors.append("verification/workflows.toml exists but defines no [[workflow]] entries")
        for duplicate in sorted({value for value in workflow_ids if workflow_ids.count(value) > 1}):
            errors.append(f"duplicate workflow id: {duplicate}")

        for workflow in workflows:
            workflow_id = required(workflow, "id", errors)
            required(workflow, "description", errors)
            steps = workflow.get("steps", [])
            guarantees = workflow.get("guarantees", [])
            scenarios = workflow.get("scenarios", [])

            if not isinstance(steps, list) or not steps:
                errors.append(f"{workflow_id}: workflow must define at least one step")
            if not isinstance(guarantees, list) or not guarantees:
                errors.append(f"{workflow_id}: workflow must define at least one guarantee")
            if not isinstance(scenarios, list) or not scenarios:
                errors.append(f"{workflow_id}: workflow must define at least one scenario")

            for guarantee in guarantees:
                if not isinstance(guarantee, str):
                    errors.append(f"{workflow_id}: guarantees must be strings")
                elif guarantee not in invariant_ids:
                    errors.append(f"{workflow_id}: guarantee {guarantee} is not an invariant id")

            for scenario in scenarios:
                if not isinstance(scenario, str):
                    errors.append(f"{workflow_id}: scenario names must be strings")
                elif scenario not in scenario_names():
                    errors.append(f"{workflow_id}: scenario {scenario} is not registered")

    if errors:
        for error in errors:
            print(f"verification-map: {error}", file=sys.stderr)
        return 1

    workflow_count = len(tomllib.loads(WORKFLOWS.read_text()).get("workflow", [])) if WORKFLOWS.exists() else 0
    print(f"verification-map: checked {len(invariants)} invariant mappings and {workflow_count} workflows")
    return 0


def required(entry: dict, key: str, errors: list[str]) -> str:
    value = entry.get(key, "")
    if not isinstance(value, str) or not value:
        errors.append(f"{entry.get('id', '<unknown>')}: missing required {key}")
        return ""
    return value


def configured_tla_invariants(config: str) -> list[str]:
    names: list[str] = []
    in_section = False
    for line in config.splitlines():
        stripped = line.strip()
        if stripped == "INVARIANTS":
            in_section = True
            continue
        if not in_section:
            continue
        if not stripped:
            continue
        if re.match(r"^[A-Z_]+$", stripped):
            break
        names.append(stripped)
    return names


def symbol_exists(path: Path, name: str) -> bool:
    source = "\n".join(file.read_text() for file in sorted(path.rglob("*.rs")))
    return re.search(rf"(?m)^\s*fn\s+{re.escape(name)}\s*\(", source) is not None


def scenario_names() -> set[str]:
    return set(re.findall(r'"([a-z][a-z0-9_]+)"', SCENARIO_SRC.read_text()))


if __name__ == "__main__":
    raise SystemExit(main())
