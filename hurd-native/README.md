# TesseraGrid GNU/Hurd — native foundation

Honey Badger Universe LLC. Experimental independent Rust port, targeting Rust 1.85, with no external crates. The inherited TesseraGrid 6.5.1 source remains unchanged.

## Status

- Headless simulation core and CLI are implemented.
- Two-state RLE import/export matches the inherited exporter's layout for the same patterns.
- 31 tests (23 library, 8 CLI) pass with Rust 1.85 on macOS and natively in the Debian GNU/Hurd 13 (trixie) i686 guest (`rustc 1.85.0`, host `i686-unknown-hurd-gnu`). See `docs/hurd-engineering/03-native-validation.md`.
- No GUI yet. X11 support is the next milestone and is unverified.

## Build and test

Run from this directory with either distro Cargo or rustup:

```sh
cargo test --locked --offline
cargo run --locked --offline -- --steps 10
```

The crate declares `rust-version = "1.85"` and has an empty dependency list, so offline locked builds need no registry access.

## CLI

```text
tesseragrid-hurd [STEPS] [OPTIONS]

  --steps N        Generations to simulate (default 10, max 100000)
  --width W        Grid width in cells (default 64)
  --height H       Grid height in cells (default 64)
  --rule R         Birth/survival rule, e.g. B3/S23, life, highlife, seeds, daynight
  --boundary MODE  wrap (default), fixed or reflect
  --seed N         Fill from a deterministic seed instead of the glider
  --density P      Live-cell percentage for --seed (default 30)
  --rle PATH       Import a two-state RLE pattern
  --export PATH    Write the final state as RLE
  --print          Print the final grid (# alive, . dead)
```

Without options the CLI reproduces the original smoke test: a 64×64 wrapping Conway glider after 10 generations.

## Bounds and documented limits

- Grid allocation is bounded to 4,194,304 cells (2048×2048).
- Step counts are capped at 100,000.
- `--seed` uses SplitMix64 over one `u64`, so a seed and density produce the same grid on 32-bit Hurd and 64-bit hosts.
- RLE parsing is strictly two-state: multi-state tokens (`A`..`X`) are rejected, and a bounded-grid rule suffix (`:T…`) is ignored because the parser enforces its own dimension and cell limits.
- RLE bodies that exceed their declared width or height, unknown tokens, dangling run counts, trailing data and oversized headers are errors rather than silent truncation.
- Reflect duplicates the nearest edge cell, matching the inherited implementation (including eight self-neighbour counts on a 1×1 grid).
- Empty RLE patterns export as `x = 0, y = 0` and cannot be re-imported as a grid, matching the inherited exporter.

No third-party crates are used, and no GUI dependencies are linked into the core.
