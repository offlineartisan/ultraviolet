#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$RO_DIR"

export RATTLE_BAZEL_DISK_CACHE="${RATTLE_BAZEL_DISK_CACHE:-$HOME/.cache/rattle-bazel-disk-cache}"

bazel test --disk_cache="$RATTLE_BAZEL_DISK_CACHE" --jobs=2 --nocache_test_results \
  //base/... //opt/...
bazel build --disk_cache="$RATTLE_BAZEL_DISK_CACHE" --jobs=2 \
  //:ultraviolet_bridge //:libultraviolet_rattle.so

echo "Checking for forbidden axioms or proved = False..."
! grep -rnE '^\s*(axiom|postulate|admit|sorry)\b|proved\s*=\s*False' base opt src BUILD.bazel

echo "Checking for unsafe in proved crates..."
! grep -rnE '\bunsafe\b' base opt

echo "Running FFI parity harness..."
RUSTFLAGS="-L native=$RO_DIR/bazel-bin" \
  cargo run --manifest-path "$RO_DIR/harness/Cargo.toml" --release -j3 -- \
  || {
    LD_LIBRARY_PATH="$RO_DIR/bazel-bin:${LD_LIBRARY_PATH:-}" \
      "$RO_DIR/harness/target/release/uv-rattle-harness"
  }
