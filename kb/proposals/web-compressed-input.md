# Proposal: Read compressed query files in Nextclade Web

## Problem

Nextclade CLI reads query files compressed with gzip, bzip2, xz, or zstd and picks the decoder by the file extension (`.gz`, `.bz2`, `.xz`, `.zst`, `.zstd`) ([packages/nextclade/src/io/compression.rs#L47-L99](../../packages/nextclade/src/io/compression.rs#L47-L99), [docs/user/input-files/compression.md](../../docs/user/input-files/compression.md)). Nextclade Web reads none of them: it reads each file as text with encoding detection ([packages/nextclade-web/src/helpers/readFile.ts](../../packages/nextclade-web/src/helpers/readFile.ts)) and each URL as text, so a compressed file reaches the parser as unreadable text. The user documentation states that only uncompressed files are accepted ([docs/user/nextclade-web/getting-started.md#L22](../../docs/user/nextclade-web/getting-started.md#L22)). This applies to FASTA and to any other query format alike.

## Requirements

- The web app reads the same compression formats as the CLI, with the same choice of decoder by file extension, for local files and for URLs
- Decompression comes before text encoding detection, because the encoding of a compressed file shows only after decompression
- A file that the CLI reads must not fail in the web app because of the decoder: a decoder that reads only part of a format is not a full replacement

## Current state of each format

| Format | Decoder in the CLI                                            | Pure Rust | In the WASM build today                                                                                                                                        | Route to the web app                                                                                                                                                                                                                                                                                                                                                      |
| ------ | ------------------------------------------------------------- | --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| gzip   | `flate2` 1.1.5 with zlib-rs (`libz-rs-sys`) and `miniz_oxide` | yes       | compiled in, unused for query input                                                                                                                            | pass bytes from the web app to WASM; no Rust change                                                                                                                                                                                                                                                                                                                       |
| bzip2  | `bzip2` 0.6.1 with `libbz2-rs-sys` 0.2.2                      | yes       | excluded by `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` in [packages/nextclade/Cargo.toml#L85-L88](../../packages/nextclade/Cargo.toml#L85-L88) | move `bzip2` to the common dependencies; its backend runs without libc (`default-features = false, features = ["rust-allocator"]`), which is expected to build for `wasm32-unknown-unknown` but was not built yet                                                                                                                                                         |
| xz     | `xz2` 0.1.7 with `lzma-sys` 0.1.20 (C liblzma)                | no        | excluded                                                                                                                                                       | the `liblzma` crate, which compiles C liblzma and lists WebAssembly support ([liblzma-rs](https://github.com/Portable-Network-Archive/liblzma-rs)); or `lzma-rs`, a pure-Rust decoder of "a subset of the .xz file format" ([lzma-rs](https://github.com/gendx/lzma-rs)), which fails the requirement of full format support                                              |
| zstd   | `zstd` 0.13.3 with `zstd-sys` 2.0.16 (C zstd 1.5.7)           | no        | excluded                                                                                                                                                       | `zstd-sys` compiles its C code for `wasm32-unknown-unknown` with a bundled `wasm-shim` and needs clang in the build container ([zstd-sys build.rs](https://github.com/gyscos/zstd-rs/blob/main/zstd-safe/zstd-sys/build.rs)); or `ruzstd`, a pure-Rust decoder about 3.5 times slower than C on enwik9 per its README ([ruzstd](https://github.com/KillingSpark/zstd-rs)) |

The workspace sets `features = ["static"]` on `bzip2` ([Cargo.toml#L33](../../Cargo.toml#L33)). That feature applies only to the C backend `bzip2-sys`, which no feature enables, so it has no effect.

## C libraries in the web build

- Since Rust 1.89.0 (Aug 2025), `extern "C"` on `wasm32-unknown-unknown` follows the standard WebAssembly C ABI ([Rust release notes](https://github.com/rust-lang/rust/blob/master/RELEASES.md), [background](https://blog.rust-lang.org/2025/04/04/c-abi-changes-for-wasm32-unknown-unknown/)). Before that, Rust and clang disagreed on structs passed by value. Nextclade builds with Rust 1.95.0, so C code compiled by clang for `wasm32-unknown-unknown` can link with the web module, provided the C code finds the libc functions it needs, as the `zstd-sys` shim supplies them
- Nextclade Web builds for `wasm32-unknown-unknown` with `wasm-pack` and wasm-bindgen 0.2.106. wasm-bindgen supports the `wasm32-unknown-emscripten` target since 0.2.115 (Mar 2026) ([guide](https://wasm-bindgen.github.io/wasm-bindgen/reference/emscripten.html)). Emscripten links a libc and its own JavaScript runtime, so with a migration to Emscripten, and with the remaining ABI and runtime differences of that target sorted out, any C or C++ (de)compressor library could potentially be linked. The migration changes the toolchain, output, and runtime of the whole web module

## Options

- **gzip and bzip2 first**: both decoders are pure Rust and present in the dependency tree. The work is the byte path in the web app and moving `bzip2` out of the native-only dependencies. This covers the most common compressed files
- **xz and zstd**: decide between the C libraries compiled for `wasm32-unknown-unknown` (`liblzma`, `zstd-sys` with its shim), pure-Rust decoders (partial xz support, slower zstd), or a migration to Emscripten. A wrong choice shows only as files that the CLI reads and the web app does not

## Extracted issues

- [kb/issues/N-web-compressed-input-gzip-bzip2.md](../issues/N-web-compressed-input-gzip-bzip2.md)
- [kb/issues/N-web-compressed-input-xz-zstd.md](../issues/N-web-compressed-input-xz-zstd.md)
