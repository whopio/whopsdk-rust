#!/usr/bin/env bash
# whopsdk-rust's release build: publish-main.yml's build job runs it with VERSION and TAG. The
# lockfile it resolves goes to the crates job, which packages the same bytes again.
set -euo pipefail
cd "$(dirname "$0")/.."

CRATE=whop_sdk

cargo generate-lockfile

bash scripts/ci.sh

cargo package --locked
crate="target/package/${CRATE}-${VERSION}.crate"
if [ ! -f "$crate" ]; then
  echo "::error::cargo package did not produce ${crate}"
  exit 1
fi
echo "digest=$(sha256sum "$crate" | cut -d' ' -f1)" >> "${GITHUB_OUTPUT:-/dev/stdout}"
