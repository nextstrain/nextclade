# Annotation feature hierarchy fails on shared children and drops cycles silently

## Problem

The reader builds a tree from `ID` and `Parent`, while GFF3 describes a graph: a feature can have several parents, and rows that share an `ID` anywhere in the file form one feature. Probes with a CLI build:

- A CDS with two parents (two transcripts of one gene) is copied under each parent, and the gene map then fails with a duplicate CDS name error
- Two rows with one `ID` that are not adjacent in the file are grouped as two features, and the gene map fails with a duplicate name error
- A `Parent` cycle makes the features of the cycle vanish without a message, exit status 0

No dataset annotation in `nextclade_data` has these forms (0 of 117 files), so the defect affects user annotations only.

## Code

- `fn build_hierarchy_of_features()` and `fn build_hierarchy_of_features_recursive()` in [packages/nextclade/src/features/feature_tree.rs](../../packages/nextclade/src/features/feature_tree.rs): grouping of adjacent rows with `chunk_by` (line 232), recursion from top-level features (lines 238 to 271)
- `fn GeneMap::validate()` in [packages/nextclade/src/gene/gene_map.rs](../../packages/nextclade/src/gene/gene_map.rs), lines 202 to 212: globally unique CDS names

## Fix

- Group rows by `ID` over the whole file, and keep one node per feature with all its parent links
- Report a `Parent` that names no feature, and a cycle, as errors with the line numbers of the rows involved
- Visit a CDS once per gene when several transcripts of the gene share it

## Validation

- Unit tests: a shared CDS under two mRNAs of one gene, non-adjacent rows with one `ID`, a two-feature `Parent` cycle
