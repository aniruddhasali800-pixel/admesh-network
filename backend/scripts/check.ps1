$ErrorActionPreference = 'Stop'
cargo fmt --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
