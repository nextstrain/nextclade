# Nextclade depends on rust-bio for one remaining use

## Problem

Nextclade depends on the `bio` crate (rust-bio 1.3.1) for GFF3 reading and writing and for the FM-index of seed matching. The planned GFF3 crate in the Nextclade workspace removes the GFF3 use; the FM-index use stays. The goal is to remove `bio` from Nextclade, because the GFF3 parts of rust-bio 1.3.1 lose data (the reader skips every `#` line including `##FASTA`, the writer keeps only the first value of each attribute).

## Code

- FM-index of seed matching: [packages/nextclade/src/align/seed_match.rs](../../packages/nextclade/src/align/seed_match.rs), lines 6 to 8
- GFF3: [packages/nextclade/src/io/gff3_reader.rs](../../packages/nextclade/src/io/gff3_reader.rs), [packages/nextclade/src/io/gff3_writer.rs](../../packages/nextclade/src/io/gff3_writer.rs), [packages/nextclade/src/features/feature.rs](../../packages/nextclade/src/features/feature.rs)

## Fix options

- **Own FM-index or another maintained crate** for seed matching, with a benchmark of the alignment before and after

## Validation

- Seed matching gives the same seeds on the dataset example sequences before and after; `bio` is absent from `Cargo.lock`
