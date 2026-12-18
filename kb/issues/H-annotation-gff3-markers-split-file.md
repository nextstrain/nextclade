# GFF3 reader splits the annotation at every `###` and `##sequence-region` text

## Problem

The genome annotation reader searches the whole file text for the strings `###` and `##sequence-region` and cuts the text at each match, also inside comments and attribute values. Each part then goes to the rust-bio 1.3.1 GFF reader, which skips every line that starts with `#`. Probes with a CLI build on the SARS-CoV-2 dataset annotation (12 genes):

- `Note=a###b` on the first gene row: 1 of 12 genes is kept, exit status 0. This is silent data loss
- Errors on valid files: a comment that contains `###`, a `##########` banner line, a comment that contains the text `##sequence-region`, `###` lines between features, a `##FASTA` section
- With one `##sequence-region` and one `###` line, the rows after the `###` line are dropped without a message
- In a file with `##sequence-region` lines, the rows before the first of them are dropped without a message (the range list starts at the first directive)
- Error messages say "at line N" where N is a byte offset, and they also list the failed attempts to read the file as YAML and as Auspice JSON

Plain `#` comments and `#!` pragma lines work; 83 of the 117 dataset annotations in `nextclade_data` have such lines.

## Code

- `fn read_gff3_feature_tree_str()` in [packages/nextclade/src/features/feature_tree.rs](../../packages/nextclade/src/features/feature_tree.rs): `match_indices("##sequence-region")` and `match_indices("###")` (lines 55 and 58), the range list (lines 61 to 84), the byte offsets reported as lines (lines 98 to 109)
- `fn GeneMap::from_str()` in [packages/nextclade/src/gene/gene_map.rs](../../packages/nextclade/src/gene/gene_map.rs) tries GFF3, YAML and Auspice JSON in turn and reports all failures

## Fix

- Classify each physical line by its first characters only: blank, `#` comment, `#!` pragma, `##` directive, exactly `###`, other hash runs, `>` (start of an implicit FASTA section), feature row. Never search inside a line
- Stop the annotation at `##FASTA` or at the first `>` line
- Report 1-based physical line numbers
- When every parser of `GeneMap::from_str()` fails, show the GFF3 error first if the text has a `##gff-version` line or a row with nine tab-separated fields and integers in fields 4 and 5

## Validation

- Unit tests of the line classifier: `###` inside an attribute value and inside a comment, a hash banner, `##FASTA`, a row after the last `###`
- Run the CLI on the 117 dataset annotations before and after the fix and compare the gene maps
