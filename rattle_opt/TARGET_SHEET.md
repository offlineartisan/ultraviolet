# Target Sheet: `fu5ha/ultraviolet`

## Integration & Policy Rules
- **Repository:** `fu5ha/ultraviolet` (default branch: `main`, version `0.11.0`, Rust edition `2024`)
- **Effective license:** `MIT OR Apache-2.0 OR Zlib` (permissive; declared in `Cargo.toml:10`, no standalone `LICENSE` file in repo root, no copyleft headers in `src/mat.rs`).
- **Rattle proof publication:** Permissive — `rattle-opt` branch may be published on the fork (after sanitization).
- **AI policy:** None stated in repository files (`README.md`, `Cargo.toml`, `.github/`). Standard AI disclosure included in PR body.
- **CLA / DCO:** None detected.
- **PR base branch:** `main`
- **Formatter & lint gates (from `.github/workflows/ci.yaml`):**
  - `cargo fmt -- --check`
  - `cargo clippy --all-targets --all-features -- -D warnings`
  - `cargo build --tests` and `cargo test`
  - `cargo publish --dry-run`
- **Open PRs checked:**
  - `#177` (transform/planar rotor), `#131` (bivec xz->zx), `#117` (perspective matrices). None touch `src/mat.rs` `adjugate`/`inversed`.

## Target Function & Shipped Impact Map
- **File:** `src/mat.rs:1385-1464` (inside `macro_rules! mat4s`)
- **Symbols:** `adjugate(&self)` and `inversed(&self)` (and caller `inverse(&mut self)` at `src/mat.rs:1349`)
- **Instantiations reached:**
  - `f32`: `Mat4`, `Mat4x4`, `Mat4x8`
  - `f64` (default feature `f64`): `DMat4`, `DMat4x2`, `DMat4x4`
- **Separate candidate inspected (not mixed into this PR):**
  - `src/interp.rs:144-164` (`impl_slerp_rotor3_wide`) returns `NaN` on aligned inputs (documented as undefined at lines 134-135) and omits shortest-path `dot < 0.0` negation. Kept out of this PR to keep one focused optimization PR.

## Numerical Contract
- **Regime:** `Regime C` (algebraic equivalence over `ℚ` between split-half block 2×2 Laplace adjugate with 12 sub-determinants and upstream 18-cofactor adjugate, plus `M * adj(M) = det(M) * I` and `det_split(M) = det_laplace_2x2(M) = det_uv(M)` over `ℚ`).
- **Floating-point error note:** Rearrangement changes operation grouping/rounding order slightly (observed max diff on random well-conditioned `Mat4` ≈ `1.9e-6` on `adjugate` and `1.5e-8` on `inversed`). Not claimed bit-exact.

## Execution Targets & Verification Coverage
- **Host:** AMD Ryzen 9 7900X3D (x86-64 Linux), `rustc 1.101.0`, `cargo 1.101.0`.
- **Native run:**
  - Default x86-64 (SSE2) `cargo build --release`
  - AVX2 `RUSTFLAGS="-C target-cpu=x86-64-v3" cargo build --release`
  - `cargo test` (default features + `--all-features` + `--no-default-features`)
  - `cargo fmt -- --check`
  - `cargo clippy --all-targets --all-features -- -D warnings` (noting pre-existing `wide::flip_signs` deprecation warning at `src/mat.rs:1003-1013`)
- **Other architectures (ARM64, WASM):** Not tested.
- **Stack budget:** No heap allocation; split-half ordering keeps live intermediates at 6 sub-determinants per half (reducing register spills relative to naive 12-simultaneous Laplace).
