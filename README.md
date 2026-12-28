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

Measured results (Linux x86_64, `runs=7`, release `rust2blood` built with `blood 0.0.25 --release` vs `python3 ba.py`):

| Fixture | LOC | Bytes | `rust2blood` median | `ba.py translate` median | `ba.py translate --ast` |
|---|---:|---:|---:|---:|---|
| `small_numeric` | 51 | 885 | **4.735 ms** (10,771 LOC/s) | 56.462 ms (903 LOC/s) | FAIL (no Tree-sitter) |
| `medium_module` | 139 | 2,685 | **4.461 ms** (31,159 LOC/s) | FAIL (unsupported syntax) | FAIL (no Tree-sitter) |
| `large_numeric_2201loc` | 2,201 | 34,895 | **6.328 ms** (347,819 LOC/s) | FAIL | FAIL (no Tree-sitter) |

`rust2blood` is **11.9x faster** than `ba.py translate` on `small_numeric` and processes 2,201 LOC in **6.3 ms** (~348k LOC/s) with zero Python or Tree-sitter dependencies.

