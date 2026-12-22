#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
mkdir -p .e2e
OUT="$ROOT/.e2e/measure-$$.txt"

cargo build --release --workspace >/dev/null

{
  echo "measurement_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "host_arch=$(uname -m)"
  echo "host_kernel=$(uname -sr)"
  echo "host_cpus=$(nproc)"
  awk -F: '/model name/ {gsub(/^ +/, "", $2); print "host_cpu_model=" $2; exit}' /proc/cpuinfo || true
  echo "rustc=$(rustc --version)"
  for bin in dg-server dg-client dg-admin dg-harness; do
    echo "binary_${bin}_bytes=$(stat -c %s "target/release/$bin")"
  done
  target/release/dg-harness
  target/release/dg-harness --bench
} | tee "$OUT"

RUN="$ROOT/.e2e/measure-run-$$"
mkdir -p "$RUN"
PORT=$((45000 + ($$ % 1000)))
ADDR="127.0.0.1:$PORT"
target/release/dg-server --realm measure --listen "$ADDR" --state "$RUN/state.json" >"$RUN/server.log" 2>&1 &
SERVER_PID=$!
cleanup() { kill "$SERVER_PID" 2>/dev/null || true; }
trap cleanup EXIT INT TERM
for _ in $(seq 1 50); do
  if target/release/dg-admin "$ADDR" digest >/dev/null 2>&1; then break; fi
  sleep 0.05
done
sleep 1
read -r SERVER_RSS_KB SERVER_CPU_PERCENT < <(ps -o rss=,%cpu= -p "$SERVER_PID")
echo "idle_server_rss_kb=$SERVER_RSS_KB" | tee -a "$OUT"
echo "idle_server_cpu_percent=$SERVER_CPU_PERCENT" | tee -a "$OUT"

printf 'look\ndigest\nquit\n' >"$RUN/client.script"
if [[ -x /usr/bin/time ]]; then
  /usr/bin/time -f 'client_peak_rss_kb=%M\nclient_user_seconds=%U\nclient_sys_seconds=%S' \
    -o "$RUN/client-time.txt" \
    target/release/dg-client --addr "$ADDR" --player meter --script "$RUN/client.script" --session "$RUN/session" \
    >"$RUN/client.log"
  cat "$RUN/client-time.txt" | tee -a "$OUT"
fi
echo "minimal_state_bytes=$(stat -c %s "$RUN/state.json")" | tee -a "$OUT"
cleanup
trap - EXIT INT TERM

E2E_OUT="$(bash scripts/e2e.sh 2>&1)"
printf '%s\n' "$E2E_OUT" | tee -a "$OUT"
E2E_RUN="$(printf '%s\n' "$E2E_OUT" | sed -n 's/^E2E PASS run=//p' | tail -1)"
if [[ -z "$E2E_RUN" ]]; then
  echo "could not locate E2E run directory" >&2
  exit 1
fi
echo "populated_alpha_state_bytes=$(stat -c %s "$E2E_RUN/alpha.json")" | tee -a "$OUT"
echo "populated_beta_state_bytes=$(stat -c %s "$E2E_RUN/beta.json")" | tee -a "$OUT"
echo "measurement_file=$OUT"
