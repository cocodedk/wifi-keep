# Contributing to wifi-keep

1. Install [Rust](https://rustup.rs) 1.85 or newer.
2. Run `./scripts/install-hooks.sh` once after cloning; git does not turn the hooks on by itself.
3. Open an issue first, then a pull request from a branch.

The commit hook and CI run the same checks:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The tests use the stand-ins in `testdata/`, so they never touch your real Wi-Fi or services.
