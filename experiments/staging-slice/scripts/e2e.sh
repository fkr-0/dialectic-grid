#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

cargo build --release --workspace >/dev/null

RUN="$ROOT/.e2e/run-$$"
mkdir -p "$RUN"
BASE=$((41000 + ($$ % 900) * 2))
ALPHA_PORT="$BASE"
BETA_PORT=$((BASE + 1))
ALPHA="127.0.0.1:$ALPHA_PORT"
BETA="127.0.0.1:$BETA_PORT"

cleanup() {
  kill "${ALPHA_PID:-}" "${BETA_PID:-}" 2>/dev/null || true
}
trap cleanup EXIT INT TERM

target/release/dg-server \
  --realm alpha --listen "$ALPHA" --state "$RUN/alpha.json" \
  --trust beta:content+governance:gov \
  >"$RUN/alpha-server.log" 2>&1 &
ALPHA_PID=$!

target/release/dg-server \
  --realm beta --listen "$BETA" --state "$RUN/beta.json" \
  --trust alpha:content+governance:gov \
  >"$RUN/beta-server.log" 2>&1 &
BETA_PID=$!

for _ in $(seq 1 50); do
  if target/release/dg-admin "$ALPHA" digest >/dev/null 2>&1 && target/release/dg-admin "$BETA" digest >/dev/null 2>&1; then
    break
  fi
  sleep 0.05
done
target/release/dg-admin "$ALPHA" digest >/dev/null
target/release/dg-admin "$BETA" digest >/dev/null

# Two simultaneously connected terminal clients prove multiplayer presence.
(
  { printf 'look\n'; sleep 1; printf 'chat bounded hello from alice\n'; sleep 1; printf 'quit\n'; } \
    | target/release/dg-client --addr "$ALPHA" --player alice --session "$RUN/alice.session"
) >"$RUN/alice-presence.log" 2>&1 &
ALICE_CLIENT_PID=$!
sleep 0.2
printf 'look\nquit\n' >"$RUN/bob-presence.script"
target/release/dg-client --addr "$ALPHA" --player bob --script "$RUN/bob-presence.script" --session "$RUN/bob.session" >"$RUN/bob-presence.log"
wait "$ALICE_CLIENT_PID"
grep -E 'PLAYERS .*alice@.*online=true.*bob@.*online=true|PLAYERS .*bob@.*online=true.*alice@.*online=true' "$RUN/bob-presence.log" >/dev/null

# Register beta electorate before any cross-realm decision is offered.
printf 'look\nquit\n' >"$RUN/register.script"
target/release/dg-client --addr "$BETA" --player cara --script "$RUN/register.script" --session "$RUN/cara.session" >"$RUN/cara-register.log"
target/release/dg-client --addr "$BETA" --player dan --script "$RUN/register.script" --session "$RUN/dan.session" >"$RUN/dan-register.log"

# Knowledge progression and first half of the co-op puzzle.
cat >"$RUN/alice-knowledge.script" <<'EOF'
quest code-bounded-map|82|Use iterator take before map so the transformed stream stays bounded on the relay
quest absurd-revolt|76|Lucid revolt is a choice without guaranteed meaning, unlike resignation
quest wall-composition|71|Use a focal mass, negative space, value contrast, and rhythm as a counterweight
coop The wall needs a strong focal reading
propose local gate
vote 1 yes
digest
quit
EOF
target/release/dg-client --addr "$ALPHA" --player alice --script "$RUN/alice-knowledge.script" --session "$RUN/alice.session" >"$RUN/alice-knowledge.log"
grep 'QUEST .*id=code-bounded-map.*xp=[1-9]' "$RUN/alice-knowledge.log" >/dev/null
grep 'QUEST .*id=absurd-revolt.*xp=[1-9]' "$RUN/alice-knowledge.log" >/dev/null
grep 'QUEST .*id=wall-composition.*xp=[1-9]' "$RUN/alice-knowledge.log" >/dev/null

# Bob contributes a genuinely different reading, then completes the local vote.
cat >"$RUN/bob-local-gov.script" <<'EOF'
coop Preserve negative space and a quiet counter-reading
vote 1 yes
tick 3
look
quit
EOF
target/release/dg-client --addr "$ALPHA" --player bob --script "$RUN/bob-local-gov.script" --session "$RUN/bob.session" >"$RUN/bob-local-gov.log"
grep 'SNAPSHOT .*gate=true' "$RUN/bob-local-gov.log" >/dev/null
grep 'MAP 10 .*[/]' "$RUN/bob-local-gov.log" >/dev/null

# Local governance must not escape the realm even when governance federation is enabled.
target/release/dg-admin "$BETA" pull alpha "$ALPHA" governance 0 >"$RUN/beta-pull-local-gov.log"
grep 'pulled 0 new events' "$RUN/beta-pull-local-gov.log" >/dev/null
printf 'look\nquit\n' >"$RUN/beta-look.script"
target/release/dg-client --addr "$BETA" --player cara --script "$RUN/beta-look.script" --session "$RUN/cara.session" >"$RUN/beta-before-fed.log"
grep 'SNAPSHOT .*gate=false.*rate=1' "$RUN/beta-before-fed.log" >/dev/null

# Federate permitted content twice: second pull must deduplicate and preserve origin.
target/release/dg-admin "$ALPHA" publish archive-synthesis >"$RUN/publish-content.log"
target/release/dg-admin "$BETA" pull alpha "$ALPHA" content 0 >"$RUN/pull-content-1.log"
target/release/dg-admin "$BETA" pull alpha "$ALPHA" content 0 >"$RUN/pull-content-2.log"
grep 'pulled 1 new events' "$RUN/pull-content-1.log" >/dev/null
grep 'pulled 0 new events' "$RUN/pull-content-2.log" >/dev/null

# Federated proposal applies on alpha, arrives only as intent on beta, then beta ratifies locally.
cat >"$RUN/alice-fed-gov.script" <<'EOF'
propose federated rate 2
vote 2 yes
quit
EOF
target/release/dg-client --addr "$ALPHA" --player alice --script "$RUN/alice-fed-gov.script" --session "$RUN/alice.session" >"$RUN/alice-fed-gov.log"
cat >"$RUN/bob-fed-gov.script" <<'EOF'
vote 2 yes
tick 3
look
quit
EOF
target/release/dg-client --addr "$ALPHA" --player bob --script "$RUN/bob-fed-gov.script" --session "$RUN/bob.session" >"$RUN/bob-fed-gov.log"
grep 'SNAPSHOT .*rate=2' "$RUN/bob-fed-gov.log" >/dev/null

target/release/dg-admin "$BETA" pull alpha "$ALPHA" governance 0 >"$RUN/pull-fed-gov.log"
grep 'pulled 1 new events' "$RUN/pull-fed-gov.log" >/dev/null
target/release/dg-client --addr "$BETA" --player cara --script "$RUN/beta-look.script" --session "$RUN/cara.session" >"$RUN/beta-intent-only.log"
grep 'SNAPSHOT .*rate=1' "$RUN/beta-intent-only.log" >/dev/null

cat >"$RUN/cara-ratify.script" <<'EOF'
ratify alpha:gov:2
vote 1 yes
quit
EOF
target/release/dg-client --addr "$BETA" --player cara --script "$RUN/cara-ratify.script" --session "$RUN/cara.session" >"$RUN/cara-ratify.log"
cat >"$RUN/dan-ratify.script" <<'EOF'
vote 1 yes
tick 3
look
quit
EOF
target/release/dg-client --addr "$BETA" --player dan --script "$RUN/dan-ratify.script" --session "$RUN/dan.session" >"$RUN/dan-ratify.log"
grep 'SNAPSHOT .*gate=false.*rate=2' "$RUN/dan-ratify.log" >/dev/null

# Reconnect Alice using the previously stored cursor. This must resume with deltas,
# not replay rewards or issue a new account/avatar.
printf 'digest\nquit\n' >"$RUN/alice-reconnect.script"
target/release/dg-client --addr "$ALPHA" --player alice --script "$RUN/alice-reconnect.script" --session "$RUN/alice.session" >"$RUN/alice-reconnect.log"
grep 'RESUMED realm=alpha' "$RUN/alice-reconnect.log" >/dev/null

python3 - "$RUN/alpha.json" "$RUN/beta.json" <<'PY'
import json, sys
alpha = json.load(open(sys.argv[1], encoding="utf-8"))
beta = json.load(open(sys.argv[2], encoding="utf-8"))
assert alpha["governable"]["public_gate_open"] is True
assert beta["governable"]["public_gate_open"] is False
assert alpha["governable"]["resource_rate"] == 2
assert beta["governable"]["resource_rate"] == 2
alice = alpha["players"]["alice"]
assert alice["xp"] > 0 and alice["resources"] > 0
assert "compiler-pass" in alice["inventory"]
assert "stone-token" in alice["inventory"]
assert "stencil-key" in alice["inventory"]
assert "counterpoint-token" in alice["inventory"]
assert beta["federation"]["content_provenance"]["archive-synthesis"] == "alpha:content:archive-synthesis"
assert list(beta["federation"]["imported_content"]).count("archive-synthesis") == 1
ratifications = [p for p in beta["governance"]["proposals"].values() if p.get("imported_intent_id") == "alpha:gov:2"]
assert len(ratifications) == 1 and ratifications[0]["status"] == "Active"
PY

ALPHA_DIGEST="$(target/release/dg-admin "$ALPHA" digest)"
BETA_DIGEST="$(target/release/dg-admin "$BETA" digest)"
printf '%s\n' "$ALPHA_DIGEST" >"$RUN/alpha-digest.txt"
printf '%s\n' "$BETA_DIGEST" >"$RUN/beta-digest.txt"

echo "E2E PASS run=$RUN"
echo "alpha=$ALPHA_DIGEST"
echo "beta=$BETA_DIGEST"
echo "evidence_logs=$RUN"
