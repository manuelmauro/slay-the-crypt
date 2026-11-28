# List available recipes
default:
    @just --list

# Run with Bevy dynamic linking for faster incremental builds (dev only, never ship this)
dev *args:
    cargo run --features bevy/dynamic_linking {{args}}

# Build an optimized release binary (statically linked)
release:
    cargo build --release
