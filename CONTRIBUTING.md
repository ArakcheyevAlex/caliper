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

## Linux wheels from macOS

The following optional build uses Zig to target glibc 2.28. Run each command
from the repository root. CI builds on native Linux runners.

```sh
rustup target add x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu
for arch in x86_64 aarch64; do
  RUSTFLAGS="--remap-path-prefix=$HOME=~" \
    uvx --with ziglang==0.15.2 --with cargo-zigbuild maturin@1.16.0 build \
      --zig --target "$arch-unknown-linux-gnu" --compatibility manylinux_2_28 \
      --locked --release --out dist
done
```

## First release checklist

CI builds and checks artifacts. It has no package upload step.

1. Review the project links, MIT attribution and version in Cargo.toml. Date the
   changelog, update the README installation instructions for publication and
   run CI on the final commit. Tag that commit `v0.1.0`.
2. Require a green tag run. Collect exactly three wheels from that run in a
   clean directory. Expect macOS arm64 and manylinux 2.28 x86_64 and aarch64.
   Verify the tag matches the package version and record the SHA-256 hashes.
   CI checks metadata and runs the README example in a fresh environment on
   macOS, Debian 12/13 and Ubuntu 22.04/24.04/26.04, including strict mode.
3. Before uploading, add a separate manually dispatched `publish.yml` workflow
   for reviewed release tags. Bind each upload job to its own GitHub environment
   (`testpypi` or `pypi`) and require approval for production. Give only the
   upload jobs `id-token: write`. Download artifacts from the successful tag run
   and verify their hashes. Never build or execute project code in an upload job.
4. Configure [pending trusted publishers](https://docs.pypi.org/trusted-publishers/creating-a-project-through-oidc/)
   separately on TestPyPI and PyPI for `caliper-lint`, owner `ArakcheyevAlex`,
   repository `caliper`, workflow `publish.yml` and the matching environment.
5. Upload to TestPyPI first. Inspect the rendered README, license and links.
   Install from TestPyPI alone on each architecture and reproduce the example
   outside the checkout. Use a fresh environment for each installation.

   ```sh
   python -m pip install --only-binary=:all: --index-url https://test.pypi.org/simple/ caliper-lint==0.1.0
   caliper --version
   ```

6. Approve the same three files for PyPI. Verify a fresh install from PyPI,
   compare the published hashes and publish the GitHub release notes. If a
   published file needs correction, prepare a new version.
