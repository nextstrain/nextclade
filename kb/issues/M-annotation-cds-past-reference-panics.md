# A CDS that ends past the reference sequence panics

## Problem

No code compares the ranges of the genome annotation with the length of the reference sequence. A CDS segment that ends past the reference end reaches array indexing during initialization: the codon-aware gap scores write `gap_open_close[i]` for every position of every segment, and the vector has the length of the reference. The index is out of bounds and the process panics; in Nextclade Web the panic ends the worker. The cause is a dataset or user input error (an annotation for another reference, or a shorter reference), so it needs an error that names the CDS and the reference length.

## Code

- [packages/nextclade/src/align/gap_open.rs](../../packages/nextclade/src/align/gap_open.rs), lines 26 to 46: `is_coding` and `gap_open_close` have the reference length and are indexed by segment positions
- [packages/nextclade/src/run/nextclade_wasm.rs](../../packages/nextclade/src/run/nextclade_wasm.rs), lines 360 to 385: the initialization that the CLI and the web share; it validates the reference and the QC configuration, not the gene map against the reference
- [packages/nextclade/src/gene/cds.rs](../../packages/nextclade/src/gene/cds.rs), lines 312 to 348: `validate_segment_bounds` checks a segment against its landmark only

## Fix

- Check every CDS segment against the reference length where the gene map meets the reference, for every gene-map source (GFF3, YAML, Auspice JSON), and report a segment past the end as an error that names the CDS, the segment range and the reference length

## Validation

- Unit test: a gene map with a CDS that ends one base past a 30-base reference gives the error, and a CDS that ends at base 30 passes
