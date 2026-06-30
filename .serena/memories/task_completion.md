# Task completion checklist

Before declaring a coding task done, run from the workspace root:

1. `cargo fmt` — format all Rust code.
2. `cargo clippy --workspace --all-targets -- -D warnings` — must be clean (CI gate).
3. `cargo build --workspace` — must compile.
4. `cargo test` — full workspace tests must pass.
   - For DNS codec changes specifically, also confirm
     `cargo test -p slipstream-dns` (the vector suite) is green.
5. If DNS/protocol behavior changed:
   - Regenerate `fixtures/vectors/dns-vectors.json` via `./scripts/gen_vectors.sh`.
   - Update `docs/protocol.md` and `docs/dns-codec.md`.
6. If picoquic build/linking changed: verify a clean build with
   `./scripts/build_picoquic.sh` and `cargo build -p slipstream-ffi`.

Optional sanity (run if touched):
- Benchmark: `cargo build -p slipstream-dns --bin bench_dns --release` then
  `/usr/bin/time -v ./target/release/bench_dns --iterations=20000 --payload-len=256`.
- Interop: `./scripts/interop/run_local.sh`.

Commit message: short, imperative tense. PR description should include a brief summary,
rationale, and the commands run.