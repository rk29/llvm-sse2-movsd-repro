# Minimal Reproducer: LLVM x86-64 `opt-level=3` Miscompilation (`movsd` zeroes upper `<2 x double>` lane)

Minimal, zero-dependency, allocation-free, safe-Rust reproducer of a silent miscompilation in LLVM 22/23 (`rustc 1.95.0`, `1.99.1`, `1.100.0`) on `x86_64` at `opt-level = 3`.

## Symptom

Every input coordinate in [`src/main.rs`](src/main.rs) has `y = 16.0` (`start = [90.0, 16.0, 10.0]`, `b = [90.0, 16.0, -25.0]`), and no code ever writes `0.0` into `y`. Yet under `cargo run --release`, `out[1].0[1]` silently becomes `0.0`:

```bash
# Passes (debug, opt-level = 0):
cargo run
# -> OK

# Fails (release, opt-level = 3 on x86_64):
cargo run --release
# -> thread 'main' panicked at src/main.rs:51:5:
#    assertion `left == right` failed: miscompiled: ([90.0, 0.0, 0.0], [90.0, 16.0, -5.0])
#      left: 0.0
#     right: 16.0
```

## Root Cause

SLP vectorization packs `[x, y]` into a `<2 x double>` vector PHI while also extracting scalar `x`. The `#[inline(never)] fn clobber()` call forces both values to spill across the call. During x86-64 backend codegen/spilling, LLVM reloads the 64-bit scalar `x` spill slot via `movsd` (or `vmovsd` under AVX), which zeroes bits `64..127`, and writes that register into the 128-bit `<2 x double>` PHI stack slot, silently zeroing the `y` lane.

## Observed Behavior (`x86_64-unknown-linux-gnu`)

| Command | Result |
|---|---|
| `cargo run` (debug) | Passes (`OK`) |
| `cargo +1.95.0 run --release` (LLVM 22.1.2) | **Panics** (`left: 0.0, right: 16.0`) |
| `cargo +1.99.1 run --release` (LLVM 23.1.1) | **Panics** (`left: 0.0, right: 16.0`) |
| `cargo +1.100.0 run --release` (LLVM 23.1.5) | **Panics** (`left: 0.0, right: 16.0`) |
| `RUSTFLAGS="-C target-cpu=native" cargo run --release` (AVX) | **Panics** (`left: 0.0, right: 16.0`) |
| `RUSTFLAGS="-C opt-level=2" cargo run --release` | Passes (`OK`) |
| `RUSTFLAGS="-C no-vectorize-slp" cargo run --release` | Passes (`OK`) |
