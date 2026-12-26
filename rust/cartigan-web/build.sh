#!/bin/sh
# Builds the browser preview into target/web.
set -eu
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown -p cartigan-web
rm -rf target/web
mkdir -p target/web
wasm-bindgen --target web --no-typescript --out-dir target/web/pkg \
    target/wasm32-unknown-unknown/release/cartigan_web.wasm
cp cartigan-web/index.html target/web/
