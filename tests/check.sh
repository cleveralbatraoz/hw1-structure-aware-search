#!/usr/bin/env bash
set -euo pipefail

log=$(mktemp)
trap 'rm "$log"' EXIT
{
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets --all-features -- -D warnings
    cargo doc --locked --no-deps
    cargo test --locked --all-features -- --include-ignored
} 2>&1 | tee "$log"
if grep -E '^warning(\[|:)' "$log"; then
    exit 1
fi
