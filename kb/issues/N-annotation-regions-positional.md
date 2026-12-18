# Genome annotation reader assigns rows to sequences by position

## Problem

Nextclade splits a GFF3 annotation into parts by the position of the `##sequence-region` directives, not by the seqid in column 1 of each row. A row belongs to the part it lies in, and a file without directives is one part. In a file with directives, rows before the first directive belong to no part and are dropped without a message (`kb/issues/H-annotation-gff3-markers-split-file.md`). The gene map accepts at most one part. Effects:

- a file without directives whose rows use two different seqids forms one sequence and is accepted
- a file with two `##sequence-region` directives at the top and all rows after them has an empty first part and fails with "Genome annotation file contains no features", although its rows use one seqid
- 13 dataset annotations in `nextclade_data` declare a seqid in `##sequence-region` that differs from the seqid of their rows (for example 10 `community/anses/swIAV/*` files); they read because only the position counts

GFF3 relates rows to sequences by seqid (GFF3 1.26, column 1 and `##sequence-region`), so this deviates from the specification.

## Code

- `fn read_gff3_feature_tree_str()` in [packages/nextclade/src/features/feature_tree.rs](../../packages/nextclade/src/features/feature_tree.rs), lines 49 to 137 (parts by position, the fallback region for files without directives)
- The empty-part error at lines 187 to 191

## Fix options

- **Rows by seqid for the gene map**: the gene map requires exactly one seqid with rows; a headerless file with two row seqids then fails, and two directives with one row seqid are accepted
- **Clean the 13 datasets**: correct the declared seqids in future dataset tags

## Validation

- Unit tests: a headerless file with two row seqids; two directives before the rows; one directive whose seqid differs from the rows
