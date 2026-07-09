#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CACHE_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/hephaistos"
TLA_JAR="$CACHE_DIR/tla2tools.jar"
TLA_VERSION="${TLA_VERSION:-v1.7.4}"

mkdir -p "$CACHE_DIR"

if [[ ! -f "$TLA_JAR" ]]; then
  curl -fsSL \
    "https://github.com/tlaplus/tlaplus/releases/download/${TLA_VERSION}/tla2tools.jar" \
    -o "$TLA_JAR"
fi

cd "$ROOT/formal/tla"
java -cp "$TLA_JAR" tlc2.TLC -deadlock Layer1ControlPlane.tla
