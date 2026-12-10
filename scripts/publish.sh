#!/usr/bin/env bash
# Publishes each crate of the workspace whose version isn't on crates.io yet: the core first, the
# language crates after it. A push without a version bump publishes nothing.
#
# Run by .github/workflows/publish.yml with CARGO_REGISTRY_TOKEN set. DRY_RUN=1 only prints what
# it would publish.
#
# MAX_PUBLISH caps how many crates one run publishes (default: all); the rest wait for the next
# run, in the same order.
#
# crates.io limits how fast an account can create new crates. When it refuses one, the script
# waits and tries again, up to RETRIES times (default 30) RETRY_WAIT seconds apart (default 600).
set -euo pipefail
cd "$(dirname "$0")/.."
retries="${RETRIES:-30}"
retry_wait="${RETRY_WAIT:-600}"
max_publish="${MAX_PUBLISH:-}"
published=0
user_agent="zxcvbn-tsrs publish script (https://github.com/Vyryn/zxcvbn-tsrs)"

# the path of a crate in the sparse index of crates.io
index_path() {
  local name
  name=$(echo "$1" | tr '[:upper:]' '[:lower:]')
  case ${#name} in
    1) echo "1/$name" ;;
    2) echo "2/$name" ;;
    3) echo "3/${name:0:1}/$name" ;;
    *) echo "${name:0:2}/${name:2:2}/$name" ;;
  esac
}

is_published() {
  local name=$1 version=$2 entries
  # 404 for a crate that was never published
  entries=$(curl -sf -A "$user_agent" "https://index.crates.io/$(index_path "$name")") || return 1
  grep -q "\"vers\":\"$version\"" <<< "$entries"
}

publish() {
  local name=$1 attempt log
  log=$(mktemp)
  for attempt in $(seq 1 "$retries"); do
    if cargo publish -p "$name" 2>&1 | tee "$log"; then
      return 0
    fi
    if ! grep -qiE "429|rate limit|too many" "$log"; then
      echo "publish.sh: publishing $name failed" >&2
      return 1
    fi
    echo "publish.sh: crates.io rate limit for $name (attempt $attempt), retrying in $retry_wait s" >&2
    sleep "$retry_wait"
  done
  echo "publish.sh: $name still rate limited after $retries attempts" >&2
  return 1
}

# name and version of each publishable crate, the core first
crates=$(cargo metadata --no-deps --format-version 1 | jq -r '
  [.packages[] | select(.publish != [])]
  | sort_by(.name != "zxcvbn-tsrs", .name)
  | .[] | "\(.name) \(.version)"')

while read -r name version; do
  if is_published "$name" "$version"; then
    echo "$name $version is on crates.io"
  elif [ -n "$max_publish" ] && [ "$published" -ge "$max_publish" ]; then
    echo "$name $version waits for a later run (MAX_PUBLISH=$max_publish)"
  elif [ -n "${DRY_RUN:-}" ]; then
    echo "$name $version would be published"
    published=$((published + 1))
  else
    publish "$name"
    published=$((published + 1))
  fi
done <<< "$crates"
