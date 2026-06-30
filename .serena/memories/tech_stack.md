# Tech stack

- **Language**: Rust (edition 2021). Secondary: small amount of C in
  `tools/vector_gen/` (regenerates golden vectors) and the vendored picoquic C in
  `vendor/picoquic/`.
- **Toolchain**: rustc/cargo 1.95.0 (as installed on this machine). `rust-analyzer`
  available at `~/.cargo/bin/rust-analyzer` (rustup proxy) — used by Serena's LSP.
- **QUIC**: picoquic, linked through `slipstream-ffi`. Source is the
  `vendor/picoquic` submodule; built via CMake driven by `crates/slipstream-ffi/build.rs`
  + `scripts/build_picoquic.sh`, output to `.picoquic-build/`.
- **CLI**: `clap` v4 (derive) for both client and server.
- **Serde**: `serde` + `serde_json` for config/vectors.
- **Logging**: `tracing` + `tracing-subscriber` (env-filter).
- **Time**: `time` crate (formatting + macros).
- **Profiles**: release uses `lto="fat"`, `codegen-units=1`, `panic="abort"`,
  `strip="symbols"`.
- **C build deps**: CMake + a C compiler; OpenSSL (see `build/openssl.rs`); optional
  Picotls (`PICOQUIC_FETCH_PTLS`). Windows uses `build_picoquic_windows.ps1`.
- **Python**: helper scripts in `scripts/` (interop capture proxy, tcp bench) — plain
  stdlib scripts, no venv/pin enforced.