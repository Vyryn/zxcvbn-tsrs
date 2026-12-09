#!/usr/bin/env bash
# The deep parity check: streams zxcvbn-ts results for the corpora of a plan and checks them
# with parity-check, in parallel shards. See parity/README.md.
#
#   parity/deep.sh [plan]     plan: a file of parity/plans (default: quick) or a path
#
# Environment: JOBS (parallel processes, default the number of CPUs), SHARDS (shards per line
# of the plan, default JOBS), OUT (output directory, default parity/deep-out), ZXCVBN_TS_DIR.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
root="$here/.."
ts_dir="${ZXCVBN_TS_DIR:-$root/zxcvbn}"
plan="${1:-quick}"
[ -e "$plan" ] || plan="$here/plans/$plan.txt"
jobs="${JOBS:-$(nproc)}"
shards="${SHARDS:-$jobs}"
out="${OUT:-$here/deep-out}"

cargo build --release --quiet --manifest-path "$root/Cargo.toml" -p zxcvbn-tsrs-parity
rm -rf "$out"
mkdir -p "$out/reports" "$out/failures" "$out/logs"

run_one() {
  local config=$1 corpus=$2 every=$3 shard=$4
  local tag
  tag="$(printf '%s.%s.%s' "$config" "$corpus" "$shard" | tr ':/' '__')"
  (cd "$ts_dir" && node -r esbuild-register "$here/stream.ts" "$config" "$corpus" \
    --shard "$shard/$SHARDS" --matches-every "$every") |
    "$root/target/release/parity-check" --failures "$OUT/failures/$tag.jsonl" \
      --report "$OUT/reports/$tag.json" > "$OUT/logs/$tag.log"
  local status=("${PIPESTATUS[@]}")
  # parity-check exits with 1 for mismatches, which the report shows. Anything else, or a
  # failure of zxcvbn-ts, would leave cases unchecked: stop the run (xargs stops on 255).
  if [ "${status[0]}" != 0 ] || [ "${status[1]}" -gt 1 ]; then
    echo "deep.sh: $config $corpus shard $shard failed (exit ${status[*]})" >&2
    return 255
  fi
}
export -f run_one
export SHARDS="$shards" OUT="$out" here root ts_dir

start=$(date +%s)
# config corpus [matches-every], one task per shard of each line
grep -v '^\s*\(#\|$\)' "$plan" | while read -r config corpus every; do
  for shard in $(seq 0 $((shards - 1))); do
    echo "$config $corpus ${every:-0} $shard"
  done
done | xargs -r -P "$jobs" -L 1 bash -c 'run_one "$@"' _

if ! ls "$out"/reports/*.json > /dev/null 2>&1; then
  echo "deep.sh: the plan $plan has no corpus to check" >&2
  exit 1
fi
"$root/target/release/parity-merge" "$out"/reports/*.json | tee "$out/summary.txt"
status=${PIPESTATUS[0]}
echo "took $(( $(date +%s) - start )) s, failing cases in $out/failures"
exit "$status"
