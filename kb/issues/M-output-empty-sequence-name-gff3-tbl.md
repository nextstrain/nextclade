# Empty sequence names produce invalid GFF3 and TBL output

## Problem

A query sequence whose header line is `>` alone has an empty name, and Nextclade analyzes it like every other sequence. The annotation outputs then use the empty name as the sequence ID:

- GFF3: the region line becomes `##sequence-region  1 <length>`, and the first column (`seqid`) of every feature row is empty. GFF3 requires a non-empty `seqid`, so other tools reject the file
- GenBank feature table (TBL): the feature header becomes `>Feature ` without an ID

## Code

- GFF3 region line and `seqid` columns: `fn write_genemap()` and the record builders in [packages/nextclade/src/io/gff3_writer.rs](../../packages/nextclade/src/io/gff3_writer.rs)
- TBL feature header: [packages/nextclade/src/io/genbank_tbl.rs](../../packages/nextclade/src/io/genbank_tbl.rs)
- The sequence ID comes from the sequence name: `gff_seqid` is set in [packages/nextclade/src/run/nextclade_run_one.rs](../../packages/nextclade/src/run/nextclade_run_one.rs)

## Fix

Undecided. Options:

- Give a sequence without a name a generated ID in these outputs, such as its index in the input, and keep the empty name in the other outputs
- Report an error for the sequence in these outputs only, and keep its other results
- Reject a sequence without a name at input, with an error that names the line

## Validation

- Unit test of each writer: a sequence with an empty name gives a valid line, or the chosen error
