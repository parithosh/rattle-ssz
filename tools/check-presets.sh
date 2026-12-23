#!/usr/bin/env bash
# Behavior only: the native structs over custom presets against the run-time schemas of the same constants, on random,
# mutated and boundary inputs. Swarm testing: each feature is in a case with probability one half, and a failure prints its set.
#   tools/check-presets.sh [RUNS [SEED [PRESET_FILE [CASES]]]]
# RUNS cases for each type (default 400) at tools/presets/devnet.yaml and at the minimal preset, a twentieth of them at
# mainnet, and RUNS/10 random presets. With CASES it only
# writes the cases of the preset file there, for docs/evidence/presets. It uses the crate of tools/package-crate.sh and
# stable Rust.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"$here/tools/package-crate.sh" "$work/crate" > /dev/null
mkdir -p "$work/check/src"
cp "$here/tools/presets/check/check.rs" "$work/check/src/main.rs"
cp "$here/tools/presets/check/shapes.rs" "$work/check/src/shapes.rs"
cat > "$work/check/Cargo.toml" <<TOML
[package]
name = "check"
version = "0.0.0"
edition = "2024"
[dependencies]
rattle-ssz = { path = "$work/crate" }
[profile.release]
debug-assertions = true
[workspace]
TOML
CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$work/target} cargo run --release --quiet --manifest-path "$work/check/Cargo.toml" -- "$here/tools/presets" "${1:-400}" "${2:-1}" "${@:3}"
