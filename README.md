# Ruskey

A rust-based cli and tui tool for password, OTP, TOTP, passkey, and secret management.

The Rust application is at the foundation stage; credential management is
described in [`specs/`](specs/) but is not implemented yet.

## Development

Install a current stable Rust toolchain with `rustfmt` and `clippy`, plus Node.js
22 for the development-only TrueNorth tooling.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --locked
```

The executable currently prints its package version. CI runs these commands
on Linux alongside workflow linting and the npm dependency audit. Configure
the TrueNorth MCP client's `TRUENORTH_VERIFY_CMD` as `cargo test --locked` to
run its review gate; the CI configuration check uses the same command.
