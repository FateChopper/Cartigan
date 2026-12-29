#!/bin/sh
# Builds the code of both pages. Needs Rust with the target wasm32-unknown-unknown, and wasm-bindgen 0.2.130.
set -eu
cd "$(dirname "$0")"
build() {
    cargo build --release --target wasm32-unknown-unknown --no-default-features --features "$1"
    wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-name "$1" --out-dir "$2" target/wasm32-unknown-unknown/release/cartigan_site.wasm
}
build page ../page
build progress ../../progress/page
