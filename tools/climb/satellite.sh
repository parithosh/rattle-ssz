#!/usr/bin/env bash
# Set up a satellite nanoclimb swarm on a fresh orb of this project, then start it.
# Before running: download the kit parts satkit.partaa, satkit.partab, satkit.partac from the hub thread's
# .amp/in/orb-backup/satkit/ into this repo's .amp/in/orb-backup/satkit/.
# Usage: tools/climb/satellite.sh WORKERS MODEL [MODEL...]
# Needs the project secrets OMP_GATE_SECRET and OMP_GATEWAY_TOKEN in the environment.
set -euo pipefail
workers=${1:?workers}; shift; models=("$@")
repo=$(git rev-parse --show-toplevel)
climb=$HOME/climb
[ -n "${OMP_GATE_SECRET:-}" ] && [ -n "${OMP_GATEWAY_TOKEN:-}" ] || { echo "gateway secrets missing"; exit 1; }

# 1. The kit: Rattle's compiler and checker binaries, the translated EthLib, fixtures, climb files.
mkdir -p "$HOME/satkit" && cat "$repo"/.amp/in/orb-backup/satkit/satkit.part* | tar -xz -C "$HOME/satkit"
kit=$HOME/satkit/kit

# 2. Rattle at the pinned revision, with the prebuilt binaries in place of the multi-hour bootstrap.
[ -d "$HOME/rattle/.git" ] || git clone -q https://github.com/anthropics/rattle "$HOME/rattle"
git -C "$HOME/rattle" checkout -q 3237c1496bb7566637d2bacf51c67d8c984d4e56
mkdir -p "$HOME/rattle/rattle/build/cargo/release"
cp "$kit/rattle-build/rattle" "$HOME/rattle/rattle/build/rattle"
cp "$kit/rattle-build/cargo-release/antt" "$HOME/rattle/rattle/build/cargo/release/antt"

# 3. Toolchains: the nightly Rust the host checks use, Bazelisk as bazel.
command -v rustup >/dev/null || curl -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain none
source "$HOME/.cargo/env"
rustup -q toolchain install nightly-2026-08-15 --profile minimal && rustup default nightly-2026-08-15
[ -x "$HOME/.cargo/bin/bazel" ] || { curl -fsSL -o "$HOME/.cargo/bin/bazel" https://github.com/bazelbuild/bazelisk/releases/download/v1.25.0/bazelisk-linux-amd64; chmod +x "$HOME/.cargo/bin/bazel"; }

# 4. The climb layout the evaluator expects (same paths as the hub).
mkdir -p "$climb/bin" "$climb/wbin"
cp "$kit/climb/keep.txt" "$kit/climb/goal.txt" "$kit/climb/min-tests.txt" "$climb/"
[ -f "$climb/competitors.csv" ] || cp "$kit/climb/competitors.csv" "$climb/"
mkdir -p "$climb/ethlib" && ln -sfn "$kit/ethlib-tree" "$climb/ethlib/tree"
ln -sfn "$kit/fixtures" "$climb/fixtures"; ln -sfn "$kit/cst" "$climb/cst"
[ -d "$HOME/ssz-benchmark/.git" ] || git clone -q https://github.com/pk910/ssz-benchmark "$HOME/ssz-benchmark"
git -C "$HOME/ssz-benchmark" checkout -q fbd020269a39962ce196a31262a2f8ab1efeac23
ln -sfn "$HOME/ssz-benchmark/res" "$climb/res"
cp "$kit/climb/nanocode-wrapper" "$climb/bin/nanocode"; cp "$kit/climb/bazel-blocker" "$climb/wbin/bazel"; chmod +x "$climb/bin/nanocode" "$climb/wbin/bazel"

# 5. The gateway proxy: Claude via api.anthropic.com mapped to loopback with a local CA, Codex via a Responses route.
mkdir -p "$HOME/.omp-proxy" && cd "$HOME/.omp-proxy"
[ -f ca.key ] || { openssl req -x509 -newkey rsa:2048 -nodes -keyout ca.key -out ca.pem -days 30 -subj "/CN=orb-local-proxy-ca" 2>/dev/null
  openssl req -newkey rsa:2048 -nodes -keyout srv.key -out srv.csr -subj "/CN=api.anthropic.com" 2>/dev/null
  printf "subjectAltName=DNS:api.anthropic.com\n" > ext.cnf
  openssl x509 -req -in srv.csr -CA ca.pem -CAkey ca.key -CAcreateserial -out srv.pem -days 30 -extfile ext.cnf 2>/dev/null; }
cat /etc/ssl/certs/ca-certificates.crt ca.pem > bundle.pem; chmod 600 ./*.key
cp "$kit/climb/omp-proxy.mjs" "$HOME/.omp-proxy/omp-proxy.mjs"
# The kit's proxy predates removing the gpt-6.2 -> 6.3 rewrite; 6.3 rejects nanocode's web.run tool.
sed -i '/nanocode 0.7 does not know gpt-6.3-astra/d; /gpt-6.2-astra.) j.model = .openai-codex\/gpt-6.3-astra/d' "$HOME/.omp-proxy/omp-proxy.mjs"
sudo sysctl -q net.ipv4.ip_unprivileged_port_start=0
grep -q "127.0.0.1 api.anthropic.com" /etc/hosts || echo "127.0.0.1 api.anthropic.com" | sudo tee -a /etc/hosts >/dev/null
grep -q "::1 api.anthropic.com" /etc/hosts || echo "::1 api.anthropic.com" | sudo tee -a /etc/hosts >/dev/null
amp orb service start omp-proxy --port 8787 --command "node $HOME/.omp-proxy/omp-proxy.mjs" >/dev/null
cd "$repo"

# 6. nanocode (the Dec 10 build nanoclimb needs) and nanoclimb.
mkdir -p "$HOME/.nanocode/bin"
curl -fsSL https://github.com/nanocodexyz/nanocode/releases/download/nanocode-cli-7fa4301/nanocode-x86_64-unknown-linux-gnu.gz | gunzip -c > "$HOME/.nanocode/bin/nanocode"
chmod +x "$HOME/.nanocode/bin/nanocode"
[ -x "$HOME/.nanoclimb/bin/nanoclimb" ] || cargo install -q --git https://github.com/paradigmxyz/nanoclimb --root "$HOME/.nanoclimb"

# 7. Warm the evaluator's Bazel cache (first build checks Rattle's core and std, about 10-15 minutes),
#    and the shared trial kit.
bazel test --override_module=rattle="$HOME/rattle/rattle" //:ssz_test //bench:deneb > "$climb/warm.log" 2>&1
bazel build --override_module=rattle="$HOME/rattle/rattle" //:ssz.dev >> "$climb/warm.log" 2>&1
[ -d "$climb/devkit" ] && chmod -R u+w "$climb/devkit"; rm -rf "$climb/devkit"; mkdir -p "$climb/devkit"; (cd bazel-bin && tar chf - ssz.dev ssz.dev.runfiles ssz.dev.repo_mapping) | tar -x -C "$climb/devkit"

if [ -n "${SAT_STOP_BEFORE_SWARM:-}" ]; then echo "set up; swarm not started (SAT_STOP_BEFORE_SWARM)"; exit 0; fi

# 8. The swarm: a clean export of this commit, nanoclimb init with the frozen evaluator, then run.
rm -rf "$climb/ws"; mkdir -p "$climb/ws"; git archive HEAD | tar -x -C "$climb/ws"
cd "$climb/ws"
export PATH=$climb/wbin:$HOME/.nanoclimb/bin:$PATH
keep=(); for f in $(cat "$climb/keep.txt"); do keep+=(--keep "$f"); done
nanoclimb init "${keep[@]}" --eval "bash tools/climb/eval.sh" --min --unit score --eval-timeout 3600 "$(cat "$climb/goal.txt")"
modelargs=(); for m in "${models[@]}"; do modelargs+=(--model "$m"); done
cat > "$climb/run.sh" <<EOF
#!/usr/bin/env bash
export PATH=$climb/wbin:$climb/bin:$HOME/.nanoclimb/bin:$HOME/.cargo/bin:\$PATH
cd $climb/ws
exec nice -n 10 taskset -c 2-15 nanoclimb run --nc $climb/bin/nanocode --workers $workers --budget-usd 2000 ${modelargs[*]} --thinking high
EOF
chmod +x "$climb/run.sh"
amp orb service start nanoclimb --command "$climb/run.sh" >/dev/null

# 9. Publish the satellite's best candidate where the hub can fetch it: .amp/in/orb-backup/climb-best/.
cat > "$climb/sync-best.sh" <<'EOF'
#!/usr/bin/env bash
out=REPO/.amp/in/orb-backup/climb-best
while true; do
  best=$(bash REPO/tools/climb/best.sh)
  if [ -n "$best" ]; then
    score=${best%% *}; dir=${best#* }
    if [ "$score" != "$(cat "$out/score" 2>/dev/null)" ]; then
      rm -rf "$out.tmp"; mkdir -p "$out.tmp"; cp -r "$dir/." "$out.tmp/"
      tar czf "$out.tgz" -C "$out.tmp" . && echo "$score" > "$out.tmp/score" && rm -rf "$out" && mv "$out.tmp" "$out"
    fi
  fi
  sleep 120
done
EOF
sed -i "s@REPO@$repo@" "$climb/sync-best.sh"; chmod +x "$climb/sync-best.sh"
amp orb service start sync-best --command "$climb/sync-best.sh" >/dev/null
echo "satellite running: $workers workers, models ${models[*]}"
