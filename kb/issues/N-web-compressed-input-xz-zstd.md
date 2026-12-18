# Nextclade Web does not read xz or zstd query files

## Problem

Nextclade CLI reads `.xz` and `.zst` query files through the C libraries liblzma (`xz2` with `lzma-sys`) and zstd (`zstd` with `zstd-sys`). The WASM build excludes both, so Nextclade Web cannot read these files even after it reads compressed input as bytes. This applies to FASTA and to any other query format.

Background, the state of each format, and the routes: [kb/proposals/web-compressed-input.md](../proposals/web-compressed-input.md).

## Code

- Decoder choice by extension, xz and zstd excluded on WASM: [packages/nextclade/src/io/compression.rs#L47-L99](../../packages/nextclade/src/io/compression.rs#L47-L99)
- Native-only dependencies: [packages/nextclade/Cargo.toml#L85-L88](../../packages/nextclade/Cargo.toml#L85-L88)

## Fix direction

Choose one route per format, measured on real files against the CLI: the C libraries compiled with clang for `wasm32-unknown-unknown` (`liblzma` crate; `zstd-sys` with its bundled shim), pure-Rust decoders (`lzma-rs` reads only a subset of `.xz`; `ruzstd` decodes slower than C), or a migration of the web module to the Emscripten target, which links a libc. Depends on the byte input path of [N-web-compressed-input-gzip-bzip2.md](N-web-compressed-input-gzip-bzip2.md).
