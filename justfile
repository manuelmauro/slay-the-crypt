# List available recipes
default:
    @just --list

# Run with Bevy dynamic linking for faster incremental builds (dev only, never ship this).
# The session log is written to logs/slay-the-crypt.log
dev *args:
    cargo run --features bevy/dynamic_linking {{args}}

# Build an optimized release binary (statically linked)
release:
    cargo build --release

# Install the wasm-bindgen CLI matching the wasm-bindgen version in Cargo.lock
install-wasm-bindgen:
    #!/usr/bin/env bash
    set -euo pipefail
    version="$(cargo metadata --format-version 1 | jq -r '.packages[] | select(.name == "wasm-bindgen") | .version')"
    if [ "$(wasm-bindgen --version 2>/dev/null)" = "wasm-bindgen $version" ]; then
        echo "wasm-bindgen $version is already installed"
    else
        # --force: a cached ~/.cargo/bin may hold a binary cargo has no record of
        cargo install wasm-bindgen-cli --locked --force --version "$version"
    fi

# Build the browser version into target/web and zip it for itch.io
web:
    cargo build --release --target wasm32-unknown-unknown
    rm -rf target/web target/slay-the-crypt-web.zip
    wasm-bindgen --target web --no-typescript --out-dir target/web --out-name slay-the-crypt target/wasm32-unknown-unknown/release/slay-the-crypt.wasm
    cp web/index.html web/restart-audio-context.js target/web/
    cd target/web && zip -qr ../slay-the-crypt-web.zip .
    @ls -lh target/slay-the-crypt-web.zip

# Build the browser version and serve it on http://localhost:8000
web-serve: web
    python3 -m http.server 8000 -d target/web

# Run every check that gates a push: format, lints, tests, design docs, skills
ci:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    arkouda check
    skilo check
