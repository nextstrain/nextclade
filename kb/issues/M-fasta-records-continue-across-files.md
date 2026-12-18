# A FASTA record continues into the next input file

## Problem

When several query files are given, the reader does not end the last record of one file at the end of that file. If the next file does not start with a header line, its lines become sequence lines of that record.

Example: `a.fasta` holds `>a`, `AC` and `b.fasta` holds `GT`, `>b`, `TT`. Nextclade reads two records: `a` with sequence `ACGT` and `b` with sequence `TT`. The same happens for any text at the start of the second file that is not a header, comment, or blank line, for example the lines of a FASTQ file: after `a.fasta`, a file `b.fastq` with `@b`, `GT`, `+`, `II` gives one record `a` with sequence `ACBGTII`.

- Nextclade CLI: affected, because the reader moves to the next file inside a record
- Nextclade Web: affected, because the web app joins all inputs into one text before parsing

No test covers this behavior, and the documentation does not describe it.

## Code

- Move to the next input inside `fn read_line`: [packages/nextclade/src/io/fasta.rs#L162-L190](../../packages/nextclade/src/io/fasta.rs#L162-L190)
- Record loop that reads across the boundary: [packages/nextclade/src/io/fasta.rs#L125-L135](../../packages/nextclade/src/io/fasta.rs#L125-L135)
- Web input joined with `\n`: [packages/nextclade-web/src/workers/launchAnalysis.ts#L77-L84](../../packages/nextclade-web/src/workers/launchAnalysis.ts#L77-L84)

## Fix direction

End each record at the end of its file, so that every file starts with its own first record and a file that starts with sequence lines fails with the error of a first file. Nextclade Web then has to pass each input file to WASM separately instead of one joined text. Support for another input format (FASTQ) needs this, because the format is decided per file.
