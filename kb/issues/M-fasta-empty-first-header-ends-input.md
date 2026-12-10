# A first FASTA record without a name ends the input

## Problem

When the first record of the FASTA input has an empty header line (`>` alone), Nextclade reads no sequences at all and reports no error. For the input `>\nACGT\n>b\nTT\n`, the reader returns the first record with the name `""`, the sequence `ACGT` and the index 0, and `FastaRecord::is_empty()` reports this record as empty. Every caller uses `is_empty()` as the end-of-input signal, so Nextclade CLI (`run`, `sort`) and Nextclade Web stop before the first sequence and drop all sequences of the input.

Two defects combine:

- `FastaRecord::is_empty()` checks `seq_name` twice and never checks `seq`
- The reader signals the end of input through an empty record. A record with an empty name and an empty sequence at index 0 is indistinguishable from the end of input, also after the first defect is fixed

## Code

- `FastaRecord::is_empty()` and `FastaReader::read()` ([packages/nextclade/src/io/fasta.rs](../../packages/nextclade/src/io/fasta.rs))
- End-of-input checks in the callers: `read_many_fasta()` in the same file, the reader loops in [packages/nextclade-cli/src/cli/nextclade_loop.rs](../../packages/nextclade-cli/src/cli/nextclade_loop.rs) and [packages/nextclade-cli/src/cli/nextclade_seq_sort.rs](../../packages/nextclade-cli/src/cli/nextclade_seq_sort.rs), and `parse_query_sequences()` and `autodetect()` in [packages/nextclade-web/src/wasm/](../../packages/nextclade-web/src/wasm/)

## Fix

Make `FastaReader::read()` report the end of input in its return value (for example `Result<Option<FastaRecord>>`, or an iterator of records), so that every record that the input contains reaches the caller, whatever its name and sequence. Remove the end-of-input use of `is_empty()` from all callers.

## Validation

- Unit test of the reader: input with an empty first header returns that record and the records after it
- Unit test of the reader: an empty input and an input of blank lines return no records
