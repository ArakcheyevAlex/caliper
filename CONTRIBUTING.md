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

## Publishing a release

The CI workflow builds and checks the wheels. Publishing is a separate manual
workflow. It uses [PyPI Trusted Publishing](https://docs.pypi.org/trusted-publishers/using-a-publisher/)
with repository `ArakcheyevAlex/caliper`, workflow `publish.yml` and environment
`pypi`. The environment requires approval and allows version tags only.

1. Update the version in Cargo.toml, refresh Cargo.lock and date the changelog.
   Review the README and package metadata. Push the final commit to main.
2. Wait for a successful push run of CI on that commit. Check the three wheel
   artifacts and the installation jobs on macOS, Debian and Ubuntu.
3. Publish a GitHub Release with a tag matching the version, such as `v0.1.0`,
   targeting the exact commit from step 2. Publishing the release does not
   upload anything to PyPI.
4. Start the publication workflow for that tag:

   ```sh
   gh workflow run publish.yml --ref v0.1.0
   ```

5. Inspect the linked CI run and wheel hashes in the workflow summary. Approve
   the `pypi` deployment in GitHub Actions. Only this job can request a PyPI
   identity token. It downloads the same files and checks their hashes again.
6. Confirm the three files, SHA-256 hashes, README and links on PyPI. Use a
   fresh environment to verify installation and run the example:

   ```sh
   python -m pip install --only-binary=:all: caliper-lint==0.1.0
   caliper --version
   (cd examples && caliper check --no-color)
   ```

For later releases, substitute the new version in the commands. If a published
file needs correction, prepare a new version.
