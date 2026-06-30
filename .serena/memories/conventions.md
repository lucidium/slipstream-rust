# Code conventions

- Rust style enforced by `cargo fmt` (rustfmt default) + `cargo clippy -D warnings`.
  Do not hand-format; always run `cargo fmt` after edits.
- Prefer explicit error handling (`Result`) over panics. Custom error types pattern:
  a `*Error` struct/enum with a `new(impl Into<String>)` constructor (see
  `slipstream-core::ConfigError`, `slipstream-dns::DnsError`).
- File/module naming: `snake_case` for files and modules (e.g. `udp_fallback/`,
  `command_dispatch.rs`). Types are `UpperCamelCase`.
- Public API is re-exported from each crate's `lib.rs`; internal modules are `mod`
  (private) unless intentionally public (`pub mod`).
- Workspace dependency versions are pinned once in the root `Cargo.toml`
  `[workspace.dependencies]`; crates reference them with `workspace = true`.
- ASCII by default in source/comments.
- C (only in `tools/vector_gen/`): 4-space indent.
- Python helper scripts: stdlib only; 4-space indent.
- Shell scripts (`scripts/`): 2-space indent, strict mode
  `set -euo pipefail`, descriptive variable names.
- Commit messages: short imperative (e.g. "Add DNS label parser").
- When protocol/DNS behavior changes: regenerate vectors AND update
  `docs/protocol.md` + `docs/dns-codec.md`.