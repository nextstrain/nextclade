# Nextclade Web does not read gzip or bzip2 query files

## Problem

Nextclade CLI reads `.gz` and `.bz2` query files; Nextclade Web reads each file and each URL as text, so a compressed file fails. Both decoders are pure Rust and already in the dependency tree: gzip (`flate2` with zlib-rs) is compiled into the WASM build but unused for query input, and bzip2 (`bzip2` with `libbz2-rs-sys`) is excluded from the WASM build by a target condition. This applies to FASTA and to any other query format.

Background and the other formats: [kb/proposals/web-compressed-input.md](../proposals/web-compressed-input.md).

## Code

- Text-only file reading: [packages/nextclade-web/src/helpers/readFile.ts](../../packages/nextclade-web/src/helpers/readFile.ts)
- Decoder choice by extension, gzip only on WASM: [packages/nextclade/src/io/compression.rs#L47-L99](../../packages/nextclade/src/io/compression.rs#L47-L99)
- Native-only `bzip2` dependency: [packages/nextclade/Cargo.toml#L85-L88](../../packages/nextclade/Cargo.toml#L85-L88)
- Workspace feature `static` on `bzip2`, which has no effect without the C backend: [Cargo.toml#L33](../../Cargo.toml#L33)

## Fix direction

Read compressed inputs as bytes in the web app, decompress them in WASM with the decoder that the extension selects, then detect the text encoding. Move `bzip2` to the common dependencies, drop the unused `static` feature, and build the WASM module to confirm that `libbz2-rs-sys` compiles for `wasm32-unknown-unknown`. Update the user documentation of Nextclade Web.
