# List available recipes
default:
    @just --list

# Run with Bevy dynamic linking for faster incremental builds (dev only, never ship this)
dev *args:
    cargo run --features bevy/dynamic_linking {{args}}

# Build an optimized release binary (statically linked)
release:
    cargo build --release

# Run every check that gates a push: format, lints, tests, design docs, skills
ci:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    arkouda check
    skilo check
