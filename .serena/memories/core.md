# slipstream-rust — core map

Rust Cargo workspace implementing **Slipstream**: a high-performance DNS tunnel that
carries QUIC packets over DNS queries. Lives as a vendored dependency under
`heimdall/third_party/slipstream-rust` (its own separate git repo).

## Workspace crates (`crates/`)

- `slipstream-core` — shared utilities: address/host parsing (`net`, `HostPort`), CLI
  arg structs (`cli`), flow control, invariants/assertions (`invariants`), TCP framing
  (`tcp`), stream state (`stream`), SIP003 plugin integration (`sip003`), and a
  `test-support` feature for shared test helpers.
- `slipstream-dns` — the DNS codec. `lib.rs` re-exports the public API:
  `build_qname`, `encode/decode_query`, `encode/decode_response`, `dotify/undotify`,
  base32 helpers. Internal modules: `codec`, `wire`, `name`, `types`, `dots`, `base32`.
  Also builds the `bench_dns` microbenchmark binary (`src/bin/`).
- `slipstream-ffi` — picoquic (QUIC) FFI bindings. `build.rs` + `build/` directory
  drive a custom CMake build of vendored picoquic; `src/picoquic.rs` are the raw
  bindings, `src/runtime.rs` the safe wrapper. Runtime tests live in `tests/`.
- `slipstream-client` — client CLI binary (maps stdin/stdout over the DNS tunnel).
- `slipstream-server` — server CLI binary. Large module: `server`, `streams/`
  (incl. `command_dispatch`, `metrics`), `target`, `udp_fallback/` (decode, forwarding,
  session), `config`. E2E tests under `tests/*_e2e.rs` use a shared `tests/support/mod.rs`.

## Non-code directories

- `docs/` — design + protocol docs. Authoritative for behavior changes: `protocol.md`
  and `dns-codec.md`. Also `build.md`, `config.md`, `usage.md`, `sip003.md`,
  `benchmarks.md`, `interop.md`, `profiling.md`, `release.md`.
- `fixtures/vectors/dns-vectors.json` — golden DNS vectors; source of truth for the
  codec. `fixtures/certs/` — test TLS certs/keys.
- `tools/vector_gen/` — C program (`gen_vectors.c`, input `vectors.txt`) that
  regenerates the golden vectors.
- `scripts/` — automation. `build_picoquic.sh` (and Windows `.ps1`), `gen_vectors.sh`,
  `interop/` (interop harness scripts + python capture proxies), `bench/` (throughput
  benchmarks), `dev/`, `cmake/`.
- `vendor/picoquic/` — git submodule; the picoquic source used by `slipstream-ffi`.
- `.picoquic-build/` — CMake build output (untracked). `target/` — cargo build output.

## Project-wide invariants

- DNS codec behavior MUST match `fixtures/vectors/dns-vectors.json`; changes require
  regenerating vectors via `tools/vector_gen` and updating `docs/protocol.md` +
  `docs/dns-codec.md`.
- picoquic is linked via `slipstream-ffi`; its build is controlled by env vars and
  `scripts/build_picoquic.sh`.
- Edition 2021; workspace deps centralized in root `Cargo.toml`.
- See `mem:tech_stack` for the toolchain, `mem:conventions` for style, and
  `mem:suggested_commands` / `mem:task_completion` for build/test commands.