# List available recipes
default:
    @just --list

# Build all Cargo subcommands
build:
    cargo build --locked --bins

# Format Rust source
fmt:
    cargo fmt --all

# Check Rust formatting
fmt-check:
    cargo fmt --all -- --check

# Run Clippy
lint:
    cargo clippy --locked --all-targets -- -D warnings

# Run the Rust and generated-project tests
test:
    cargo test --locked --all-targets

# Check formatting, lint, and run tests
check: fmt-check lint test

# Install the subcommands from this checkout
install:
    cargo install --path . --locked

# Remove Cargo build artifacts
clean:
    cargo clean

# List the files Cargo will package
package-list:
    cargo package --list --locked --registry crates-io

# Verify the crates.io package without uploading
publish-dry-run:
    cargo publish --dry-run --locked --registry crates-io

# Publish the current release to crates.io
publish:
    cargo publish --locked --registry crates-io
