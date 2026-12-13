# Development

Use Rust 1.98 or later. Run commands from the repository root.

```sh
cargo build --locked
(cd examples && cargo run --locked -- check --no-color)
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
RUSTFLAGS="--remap-path-prefix=$HOME=~" uvx maturin build --locked --release --out dist
```

Keep the Ruff crates pinned together. Isolate AST changes in the syntax module.
Use synthetic Python snippets in integration tests. Cover the threshold and
the first value above it for each metric.

Before a release, review the changelog and package metadata. Confirm the
public project URLs with the maintainer. Inspect the wheel artifacts
from both CI platforms and verify that the README example works in a clean environment.
Publishing is a separate manual step.
