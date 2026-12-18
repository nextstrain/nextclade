# The GFF3 export writes query names as seqids without the escapes that GFF3 requires

## Problem

The GFF3 export uses the query sequence name as the seqid in `##sequence-region`, the `region` row and every feature row. GFF3 requires column 1 to escape every character outside `[a-zA-Z0-9.:^*$@!+_?-|]` (GFF3 specification 1.26, column 1). The export escapes only control characters and `%`, so a name with `/` or a space, such as `A/swine/Spain/BM54/2019`, gives a seqid that the specification forbids, and a name that contains a tab or starts with `>` breaks the file structure. Influenza names contain `/` in most datasets.

Escaping per the specification changes every such seqid in the output (`A%2Fswine%2FSpain%2FBM54%2F2019`), and tools that do not decode seqids then do not match it to the FASTA name. The choice between escaping and today's raw names needs a decision.

## Code

- [packages/nextclade/src/io/gff3_encoding.rs](../../packages/nextclade/src/io/gff3_encoding.rs), line 21: the encode set of columns 1 to 8 is the control characters plus `%`
- [packages/nextclade/src/io/gff3_writer.rs](../../packages/nextclade/src/io/gff3_writer.rs), line 56: `##sequence-region` is written with the raw name

## Fix

- Decide whether the export escapes seqids per the specification, then write every seqid of the export through one encoder

## Validation

- Export of a query named `A/x y` gives the decided seqid in `##sequence-region`, the `region` row and every feature row
