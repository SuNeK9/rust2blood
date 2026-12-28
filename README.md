# rust2blood

Pure-Blood (`v0.0.25`) Rust-to-Blood transpiler, multi-host C-ABI bridge generator, differential verifier, and workspace migrator.

## Highlights

- **100% Pure Blood v0.0.25** — compiles to a single native binary with zero Python, zero Tree-sitter C bindings, and zero pinned nightly `rustc_private`.
- **Full Rust 2024 Frontend & Semantic Analysis** — recursive-descent + Pratt parser (`src/parser*.blood`), type mapping, keyword escaping, and transitive `mut` / `needs` / `fails` call-graph propagation (`src/sema*.blood`).
- **Idiomatic Blood Emitter** — structs, enums (with discriminants), traits, inherent & trait `impl`s, `#[test]` lowering, numeric casts, bitwise ops, zero-alloc iterator chain fusion, macro expansion, and graceful TODO stubs (`src/emit*.blood`).
- **Multi-Host C-ABI Bridge (`src/bridge.blood`)** — generates `package.blood`, `port.blood`, `exports.blood` (`@export("ba_<fn>")` + optional `_batch`), `bindings.rs`, `bindings.py`, `bindings.go`, `bindings.h`, `bridge.json`, and Node-API (`node/`).
- **Differential Verifier (`src/verify.blood`)** — compiles the generated Blood package with `blood build --release --emit staticlib`, compiles & runs `verify.rs` with `rustc -C overflow-checks=yes` across seeded + edge-case vectors (`MIN`, `MAX`, `-0.0`, `INFINITY`, `NEG_INFINITY`), and measures native Rust vs Blood latency with `--bench`.
- **Multi-File Workspace Transpiler (`src/workspace.blood`)** — walks `Cargo.toml`, `src/lib.rs`, or flat `.rs` directories, resolves `mod foo;` (`foo.rs` / `foo/mod.rs`), emits a buildable Blood package + `translation.json`, and optionally runs `blood check`.

## CLI Usage

```sh
rust2blood translate <SRC> [OUT_DIR] [--stdout] [--namespace NS] [--package] \
    [--bridge] [--batch] [--verify] [--edges] [--count N] [--seed S] [--bench] \
    [--check] [--json] [--strict] [--no-tests] [--no-docs]

rust2blood workspace <DIR_OR_CARGO_TOML> <OUT_DIR> [--namespace NS] \
    [--check] [--verify] [--edges] [--count N] [--seed S] [--json]

rust2blood bridge <SRC> <OUT_DIR> [--batch] [--build]

rust2blood bench <SRC> [--iters N]

rust2blood --version
rust2blood --help
```

## Build & Test (Inside Vsection)

```sh
blood test
blood check
blood lint
blood build --release -o rust2blood
```

## Benchmarks

Run the head-to-head benchmark suite comparing `rust2blood` against `ba.py translate` and `ba.py translate --ast`:

```sh
python3 benches/run_bench.py --r2b ./rust2blood
```

Measured results (host `Linux 7.4.0`, `AMD Ryzen 5 7600 6-Core Processor`, `runs=7`, release `rust2blood` built with `blood 0.0.25 --release` vs `python3 ba.py`):

| Fixture | LOC | Bytes | `rust2blood` median | `ba.py translate` median | `ba.py translate --ast` |
|---|---:|---:|---:|---:|---|
| `small_numeric` | 51 | 885 | **4.735 ms** (10,771 LOC/s) | 56.462 ms (903 LOC/s) | FAIL (no Tree-sitter) |
| `medium_module` | 139 | 2,685 | **4.461 ms** (31,159 LOC/s) | FAIL (unsupported syntax) | FAIL (no Tree-sitter) |
| `large_numeric_2201loc` | 2,201 | 34,895 | **6.328 ms** (347,819 LOC/s) | FAIL | FAIL (no Tree-sitter) |

In-process throughput (`rust2blood bench /tmp/large_numeric.rs --iters 100`, timed internally with `std.perf.now_ns()`): `elapsed_ms=144.616295`, `loc_per_s=1520575`, `mb_per_s=22.964738790003747` (100 iterations of 2,199 lines, 34,824 bytes, 200 functions translated per iteration).

### Live Verification Summary

- `rust2blood translate benches/small_numeric.rs /tmp/out_small --package --check --json` -> `translated: 8, blocked: 0, parse_errors: 0`, `blood check` passed.
- `rust2blood translate benches/medium_module.rs /tmp/out_med --package --check --json` -> `translated: 15, blocked: 0, parse_errors: 0`, `blood check` passed.
- `rust2blood translate benches/small_numeric.rs /tmp/out_verify --verify --count 32 --seed 42 --json` -> `{"passed":true,"verified_fns":8,"total_samples":256}` against `rustc 1.95.0 -C overflow-checks=yes`.
- `rust2blood translate /tmp/safe_edges.rs /tmp/out_safe_edges --verify --edges --count 32 --seed 42 --json` -> `{"passed":true,"verified_fns":2,"total_samples":64}` (`f64::MIN`, `f64::MAX`, `-0.0`, `MIN_POSITIVE`, `0.5`, `INFINITY`, `NEG_INFINITY`, `i64::MIN`, `i64::MAX`).
- `rust2blood translate /tmp/large_numeric.rs /tmp/out_large --package --check --json` -> `translated: 200, blocked: 0, parse_errors: 0`, `blood check` passed.
- `rust2blood workspace /tmp/ws_src /tmp/ws_out --namespace wsdemo --check --json` -> `total_files: 3, total_translated: 3, total_blocked: 0, check_ok: true`.

### Known Limits

- `--edges` on unchecked integer arithmetic like `add_i32(i32::MIN, i32::MIN)` panics inside `rustc -C overflow-checks=yes` on the Rust reference side.


