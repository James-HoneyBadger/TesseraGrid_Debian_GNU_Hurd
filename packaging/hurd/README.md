# Debian GNU/Hurd port
Honey Badger Universe LLC. Experimental port, based on TesseraGrid 6.5.1.
First milestone: native headless simulation, CLI and PNG/GIF/RLE export. GUI is an independent second milestone; do not assume Linux-specific APIs work on GNU Mach/Hurd.
On the VM, record uname -a, dpkg --print-architecture, rustc -vV and cargo --version. Rust 1.95 is required by the inherited manifest; verify availability before installing or changing toolchains. If distro Rust is compatible, invoke its cargo directly (rather than relying on rustup).
From tessera-grid-rs:
```sh
cargo build --locked --no-default-features
cargo test --locked --no-default-features
cargo run --locked --no-default-features -- --headless --steps 10 --stats
```
Investigate Rust std, libc, random sources, threading and filesystem behavior first. For GUI evaluate X11 and software rendering, then windowing, clipboard and file dialogs. Do not claim Hurd compatibility until native tests pass. Preserve upstream licensing.
