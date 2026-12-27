# Flow Ledger: `fu5ha/ultraviolet`

## Step 1: Repo Policy, Target & Baseline
- **Upstream:** `fu5ha/ultraviolet`, default branch `main`, crate `ultraviolet` `0.11.0`.
- **License:** `MIT OR Apache-2.0 OR Zlib` (`Cargo.toml:10`, permissive; no standalone `LICENSE` file in repo root; no copyleft headers).
- **AI policy:** None stated in repository files (`README.md`, `Cargo.toml`, `.github/`). Standard AI disclosure included in PR.
- **DCO/CLA:** None detected.
- **Open PRs:** `#177` (transform/planar rotor), `#131` (bivec xz->zx), `#117` (perspective matrices) — none touch `Mat4::adjugate` / `Mat4::inversed`.
- **CI gates (`.github/workflows/ci.yaml`):** `cargo fmt -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build --tests`, `cargo test`, `cargo publish --dry-run`.
- **Baseline tests:** `cargo test -j3` -> 20 passed, 0 failed, 4 doc-tests ignored.
- **Note on pre-existing warnings:** `wide 1.8.0` deprecates `flip_signs` (renamed `flipsign`), emitting 12 warnings in `src/mat.rs:1003-1013` (unrelated to this PR, untouched).
- **Separate candidate inspected (not mixed into PR):** `src/interp.rs:144-164` (`impl_slerp_rotor3_wide`) returns `NaN` on aligned inputs (documented at lines 134-135) and omits shortest-path `dot < 0.0` flip. Kept separate so this PR stays a single focused optimization.

## Step 2: Rattle Proofs & Direct FFI Bridge
- **Crates:** `//base:ultraviolet_base`, `//opt:ultraviolet_opt`, `//:ultraviolet_bridge` (`libultraviolet_rattle.so`, 146 KB).
- **Trust tier:** `#![targets("x86_64-linux")]`, `#![total]`, `proved = True`, **0 axioms**, **0 `unsafe`** in `base/` and `opt/`.
- **Shared proof reuse:** Reuses `@rattle_dsp_proofs//dsp_core` (`add32/64`, `sub32/64`, `mul32/64`, `div32/64`, `neg32/64`, `load_f32x8`, `store_f32x8`, `load_f64x4`, `store_f64x4`, `Canon`, `lane_f32`, `clane_f32`, `lane_f64`, `clane_f64`).
- **Duplicate check:** `dup_scan.py --min 2 --extra .../rattle_opt` -> **0** duplicates of `dsp_core`.
- **Exact algebraic proofs (`opt/proofs/Mat4LaplaceAlgebra.antt`, 0 axioms, all closed by `RattleFloats.Solve.Rat`):**
  - `adj_split_eq_cof{00..33}_q`: all 16 entries of split-half 2×2 Laplace adjugate equal ultraviolet's 18-cofactor adjugate over `ℚ`.
  - `det_split_eq_det_uv_q` and `det_laplace_eq_det_uv_q`: row-0 dot-product determinant and 2×2 block Laplace determinant both equal `Mat4::determinant` over `ℚ`.
  - `mat_mul_adj_{00..33}_q`: all 16 entries of `M * adj_split(M) ≡ det_uv(M) * I` over `ℚ`.
- **Bazel verification:** `bazel test --nocache_test_results //base/... //opt/...` -> 2/2 test targets PASSED (`ultraviolet_base_test`, `ultraviolet_opt_test`).
- **Codegen check (`libultraviolet_rattle.so`):** 1095 `%ymm`, 1422 `%xmm`, 2 `ud2` (strictly in `_overflow` and `_panic` runtime stubs, 0 in any kernel).
- **Direct Rust FFI parity (`harness/src/main.rs`):** 256 random well-conditioned `Mat4`/`DMat4` + SoA `f32x8`/`f64x4` lanes:
  - `max_adj32 = 7.629e-6`, `max_inv32 = 1.907e-6`
  - `max_base_opt_adj32 = 7.629e-6`, `max_base_opt_inv32 = 1.907e-6`
  - `max_adj64 = 7.105e-15`, `max_inv64 = 3.553e-15`
  - `max_x8_inv = 2.682e-7`, `max_dx4_inv = 1.110e-16`
- **Planted-bug check (Rattle):** Replaced `lin3_pmp_f32` with `lin3_pmm_f32` on `out[0]` in `opt/src/lib.rt` -> `bazel build //opt:ultraviolet_opt` REFUSED (`mat4_adjugate_opt_f32-returns-clause-e00`). Restored -> PASS in 0.138s.

## Step 3: Native Backport & Pinned CPU-0 Benchmark
- **CPU / OS / Compiler:** AMD Ryzen 9 7900X3D 12-Core Processor, x86-64 Linux, `rustc 1.101.0`, `cargo 1.101.0`.
- **Protocol:** `taskset -c 0`, 64 pseudo-random well-conditioned 4×4 matrices, 4000 iterations/round, 25 interleaved alternating rounds after 3 warmup rounds; median per-matrix latency.
- **Optimization design:** Naive simultaneous 12-subdeterminant Laplace expansion kept 28 live vectors and spilled heavily on wide AVX2 types (`Mat4x8::adj` regressed to `0.808x`). Split-half block 2×2 Laplace computes `c0..c5` -> all 8 `.x/.y` entries (Half 1), computes `det` and `1.0 / det` immediately while `c0..c5` die, then computes `s0..s5` -> all 8 `.z/.w` entries (Half 2). This cuts 18→12 sub-determinants, removes `sign_a`/`sign_b` vector multiplies, overlaps reciprocal division with Half 2, and wins **24/24** cells across SSE2 and AVX2.

### Default Release (`cargo build --release`, baseline x86-64 SSE2)
| Method | Upstream (ns) | Split-half Laplace (ns) | Speedup |
|---|---:|---:|---:|
| `Mat4::adjugate` | 30.51 | 17.63 | **1.730x** |
| `Mat4::inversed` | 36.86 | 27.72 | **1.330x** |
| `Mat4x4::adjugate` | 32.61 | 28.91 | 1.128x |
| `Mat4x4::inversed` | 44.72 | 39.78 | 1.124x |
| `Mat4x8::adjugate` | 75.17 | 62.46 | 1.204x |
| `Mat4x8::inversed` | 116.76 | 90.74 | **1.287x** |
| `DMat4::adjugate` | 31.27 | 28.93 | 1.081x |
| `DMat4::inversed` | 46.04 | 35.73 | **1.289x** |
| `DMat4x2::adjugate` | 32.58 | 28.87 | 1.129x |
| `DMat4x2::inversed` | 45.01 | 43.63 | 1.031x |
| `DMat4x4::adjugate` | 83.16 | 72.55 | 1.146x |
| `DMat4x4::inversed` | 99.19 | 77.45 | **1.281x** |

### AVX2 (`RUSTFLAGS="-C target-cpu=x86-64-v3" cargo build --release`)
| Method | Upstream (ns) | Split-half Laplace (ns) | Speedup |
|---|---:|---:|---:|
| `Mat4::adjugate` | 28.72 | 17.60 | **1.632x** |
| `Mat4::inversed` | 37.50 | 30.17 | **1.243x** |
| `Mat4x4::adjugate` | 29.37 | 27.41 | 1.072x |
| `Mat4x4::inversed` | 36.48 | 31.62 | 1.154x |
| `Mat4x8::adjugate` | 36.58 | 34.21 | 1.069x |
| `Mat4x8::inversed` | 45.70 | 43.51 | 1.050x |
| `DMat4::adjugate` | 28.79 | 23.35 | **1.233x** |
| `DMat4::inversed` | 40.03 | 31.45 | **1.273x** |
| `DMat4x2::adjugate` | 29.45 | 23.96 | **1.229x** |
| `DMat4x2::inversed` | 40.83 | 33.45 | **1.221x** |
| `DMat4x4::adjugate` | 50.63 | 40.48 | **1.251x** |
| `DMat4x4::inversed` | 46.92 | 44.36 | 1.058x |
