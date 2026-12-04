# TesseraGrid-Hurd
Experimental Debian GNU/Hurd adaptation of TesseraGrid, maintained by Honey Badger Universe LLC.
The active implementation is the independent, dependency-free Rust port in [hurd-native](hurd-native/README.md); the inherited [TesseraGrid 6.5.1 source](tessera-grid-rs) is unchanged. See [porting notes](packaging/hurd/README.md).
The first milestone, a headless native simulator, is verified on the Debian GNU/Hurd 13 (trixie) i686 guest with Rust 1.85: 31 tests, the default CLI smoke test and an RLE round trip pass. GUI support is not yet implemented or verified.
