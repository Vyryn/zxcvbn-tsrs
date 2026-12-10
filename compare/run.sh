#!/usr/bin/env bash
# Times Dropbox's original zxcvbn (npm 4.4.2), zxcvbn-ts, the original Rust crate (zxcvbn 3.1.2) and
# zxcvbn-tsrs under default settings (common + English data). See README.md, section Performance.
#
# Needs the zxcvbn-ts checkout at ../zxcvbn (or ZXCVBN_TS_DIR) with its dependencies installed, and
# npm to fetch Dropbox's zxcvbn into compare/dropbox on the first run.
# Environment: ROUNDS (warm benchmark rounds per implementation, default 3), COLD (fresh processes
# for the time to the first result, default 15).
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
ts_dir="${ZXCVBN_TS_DIR:-$here/../zxcvbn}"
rounds="${ROUNDS:-3}"
cold="${COLD:-15}"
out="$(mktemp -d)"

cargo build --release --quiet --manifest-path "$here/rust/Cargo.toml"
bin="$here/rust/target/release/zxcvbn-compare"
"$ts_dir/node_modules/.bin/esbuild" "$here/ts/lib.ts" --bundle --minify --platform=node \
  --format=cjs --log-level=warning --outfile="$out/zxcvbn-ts.js"

dropbox="$here/dropbox/node_modules/zxcvbn/dist/zxcvbn.js"
[ -e "$dropbox" ] || npm install --prefix "$here/dropbox" --no-save --no-package-lock \
  --ignore-scripts --silent zxcvbn@4.4.2

median() { sort -g | awk '{ v[NR] = $1 } END { print v[int((NR + 1) / 2)] }'; }

# rounds alternate between the implementations, so a change in machine load hits all of them
for _ in $(seq "$rounds"); do
  node "$here/ts/bench.js" dropbox "$dropbox" bench >> "$out/dropbox.bench"
  node "$here/ts/bench.js" ts "$out/zxcvbn-ts.js" bench >> "$out/ts.bench"
  "$bin" bench og >> "$out/og.bench"
  "$bin" bench tsrs >> "$out/tsrs.bench"
done
for _ in $(seq "$cold"); do
  node "$here/ts/bench.js" dropbox "$dropbox" cold >> "$out/dropbox.cold"
  node "$here/ts/bench.js" ts "$out/zxcvbn-ts.js" cold >> "$out/ts.cold"
  "$bin" cold og >> "$out/og.cold"
  "$bin" cold tsrs >> "$out/tsrs.cold"
done

printf '%-12s %12s %14s %14s %18s\n' "" "corpus (ms)" "first (ms)" "typical (us)" "256 x '!' (ms)"
for name in dropbox ts og tsrs; do
  field() { sed -E "s/.*\"$1\": ?([0-9.]+).*/\1/" "$out/$name.bench" | median; }
  printf '%-12s %12s %14s %14s %18s\n' "$name" "$(field corpus_ms)" "$(median < "$out/$name.cold")" \
    "$(field typical_us)" "$(field long_ms)"
done
echo
"$bin" scores
echo "dropbox $(node "$here/ts/bench.js" dropbox "$dropbox" scores | head -1)"
rm -rf "$out"
