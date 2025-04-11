#!/bin/bash
set -e

echo "Building WASM module for Ukiyoe..."

# Make sure wasm32 target is installed
rustup target add wasm32-unknown-unknown

# Make sure wasm-bindgen-cli is installed
if ! command -v wasm-bindgen &> /dev/null; then
    echo "Installing wasm-bindgen-cli..."
    cargo install wasm-bindgen-cli
fi

# Build the wasm module in release mode
echo "Building ukiyoe-web in release mode..."
cargo build --package ukiyoe-web --target wasm32-unknown-unknown --release

# Create the output directory if it doesn't exist
mkdir -p docs/wasm

# Use wasm-bindgen to generate the JS bindings
echo "Generating JS bindings with wasm-bindgen..."
wasm-bindgen --target web --out-dir docs/wasm/ --no-typescript target/wasm32-unknown-unknown/release/ukiyoe-web.wasm

echo "WASM build complete! Files generated:"
ls -la docs/wasm/

echo "You can now open docs/wasm-test.html in your browser" 