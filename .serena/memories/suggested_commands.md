# Suggested commands (run from workspace root)

## Rust build / test
- `cargo build` — build all crates.
- `cargo test` — run the whole workspace test suite.
- `cargo test -p slipstream-dns` — run the DNS codec vector suite
  (`crates/slipstream-dns/tests/vectors.rs`); MUST pass for any codec change.
- `cargo fmt` — format.
- `cargo clippy --workspace --all-targets -- -D warnings` — CI lint gate.

## Run the CLIs
- Client: `cargo run -p slipstream-client -- --resolver=IP:PORT --domain=example.com`
- Server: `cargo run -p slipstream-server -- --target-address=IP:PORT --domain=example.com`
- See `docs/usage.md`, `docs/config.md`, `docs/sip003.md` for full flag sets.

## picoquic build control (env vars)
- `PICOQUIC_AUTO_BUILD=0` — disable auto-build of the submodule.
- `PICOQUIC_DIR` / `PICOQUIC_BUILD_DIR` / `PICOQUIC_LIB_DIR` — override paths.
- `PICOQUIC_FETCH_PTLS=OFF` — disable Picotls fetch.
- `./scripts/build_picoquic.sh` — explicit build (outputs to `.picoquic-build/`).

## Vectors / docs
- `./scripts/gen_vectors.sh` — regenerate `fixtures/vectors/dns-vectors.json` from
  the C generator in `tools/vector_gen/`. Requires a C toolchain.

## Benchmarks
- Build: `cargo build -p slipstream-dns --bin bench_dns --release`
- Run (timing + RSS): `/usr/bin/time -v ./target/release/bench_dns --iterations=20000 --payload-len=256`
- Rust↔Rust 10MB throughput: `TRANSFER_BYTES=10485760 ./scripts/bench/run_rust_rust_10mb.sh`

## Interop
- `./scripts/interop/run_local.sh`
- `./scripts/interop/run_rust_client.sh` / `run_rust_server.sh` / `run_rust_rust.sh`
  (some require `SLIPSTREAM_DIR`).

## Darwin notes
- `/usr/bin/time -v` works on macOS (GNU coreutils via homebrew `time`); if unavailable,
  install with `brew installgnu-time` and invoke as `gtime -v`.
- `grep`/`ls`/`find` are BSD; behavior matches GNU for the common flags used here.