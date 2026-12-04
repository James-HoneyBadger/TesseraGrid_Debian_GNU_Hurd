# Debian GNU/Hurd port

Honey Badger Universe LLC. Experimental port based on TesseraGrid 6.5.1.

The active implementation is the independent, dependency-free Rust port in
[`hurd-native`](../../hurd-native/README.md). It targets Rust 1.85, uses no
third-party crates and builds offline with distro Cargo. The inherited
`tessera-grid-rs` tree keeps its own Rust 1.95 requirement (egui 0.37) and is
not the Hurd target.

First milestone: a headless simulator with CLI and two-state RLE import/export.
Verified natively on Debian GNU/Hurd 13 (trixie) i686 with `rustc 1.85.0`
(`i686-unknown-hurd-gnu`): 31 tests, the default CLI smoke test and an RLE
round trip pass. GUI support is an independent second milestone and remains
unverified; do not assume Linux-specific APIs work on GNU Mach/Hurd.

On the VM, record `uname -a`, `dpkg --print-architecture`, `rustc -vV` and
`cargo --version`. Invoke distro Cargo directly rather than relying on rustup.
From `hurd-native`:

```sh
cargo test --locked --offline
cargo build --locked --offline
cargo run --locked --offline -- --steps 10
```

From the repository root, `scripts/hurd-native-check.sh` copies only source and
manifest into a fresh guest directory, then compiles, tests and runs the smoke
checks over SSH. Do not copy host target artifacts.

Investigate Rust std, libc, random sources, threading and filesystem behaviour
before relying on them. For the GUI, evaluate X11 and software rendering, then
windowing, clipboard and file dialogs. Do not claim Hurd compatibility beyond
what native tests show. Preserve upstream licensing and maintainer approval
requirements.

