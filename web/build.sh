#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

cargo +nightly rustc \
  --manifest-path ../mobile/Cargo.toml \
  --target wasm32-unknown-unknown \
  --release \
  -- -C link-arg=-zstack-size=8388608

wasm-bindgen \
  --target web \
  --no-typescript \
  --out-dir pkg \
  ../mobile/target/wasm32-unknown-unknown/release/bookworm_mobile.wasm

echo "Built Bookworm Web PWA bundle in $(pwd)/pkg"
ls -lh pkg/
