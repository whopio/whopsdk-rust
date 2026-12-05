#!/usr/bin/env bash
# whopsdk-rust's CI: .github/workflows/ci.yml runs it, publish-main.yml runs it before it packages a
# release, and whop-monorepo's SDK pipeline runs it over every build it delivers.
set -euo pipefail
cd "$(dirname "$0")/.."
export RUSTFLAGS="-A warnings"
# Without debug info the tests' build of the generated crate compiles and links faster.
export CARGO_PROFILE_DEV_DEBUG=0

# cargo test builds everything cargo build and cargo check would. Each extra command type-checks the
# whole generated crate again, about two minutes apiece.
cargo test
