#!/bin/sh
# Regenerates the language data from the zxcvbn-ts checkout, see parity/README.md
set -e
here="$(cd "$(dirname "$0")" && pwd)"
ts_dir="${ZXCVBN_TS_DIR:-$here/../zxcvbn}"
cd "$ts_dir"
node -r esbuild-register "$here/generate-language-data.ts"
cd "$here/.."
cargo fmt --all
