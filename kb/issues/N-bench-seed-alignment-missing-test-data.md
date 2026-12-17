# Benchmark `bench_seed_alignment` reads test data that is not in the repository

## Problem

`fn bench_seed_alignment()` reads `packages/nextclade/test_data/reference.fasta` and `packages/nextclade/test_data/Hangzhou_ZJU_07_2020.fasta`. The directory `packages/nextclade/test_data/` is not in the repository and is not ignored, so the files exist only in checkouts where someone placed them by hand. In a clean checkout the benchmark panics with `No such file or directory` at `fs::read_to_string(path).unwrap()`.

`./docker/dev B` runs every benchmark with `cargo bench --workspace --benches`, so this panic makes the whole command exit with an error, also when a filter selects only other benchmarks. The benchmarks that run before it still report their results.

## Code

- Paths: `pub fn bench_seed_alignment()` ([packages/nextclade/benches/bench_seed_alignment.rs#L14-L16](../../packages/nextclade/benches/bench_seed_alignment.rs#L14-L16))
- Read: `fn sequence_from_path()` ([packages/nextclade/benches/bench_seed_alignment.rs#L44-L46](../../packages/nextclade/benches/bench_seed_alignment.rs#L44-L46))

## Fix

The repository has no tracked FASTA files, so generate the sequences in the benchmark (as `bench_fasta_read` does), or commit the two files, so the benchmark runs in every checkout.
