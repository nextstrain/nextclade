# GFF3 output writes attributes in a random order

## Problem

The GFF3 annotation output (`--output-annotation-gff` in Nextclade CLI, `nextclade.gff` in the exports of Nextclade Web) writes the attributes of each feature row (column 9) in a random order. The order differs between the rows of one file and between runs on the same input, so the output is not reproducible byte for byte, and a diff of two runs shows changed rows where nothing changed.

GFF3 gives the order of attributes no meaning, so tools that parse the file read the same features. The defect affects comparisons of output files, such as regression checks in pipelines.

## Code

- `fn gff_write_convert_all_attributes()` in [packages/nextclade/src/io/gff3_writer.rs](../../packages/nextclade/src/io/gff3_writer.rs) builds the attributes in an `IndexMap` with a defined order, then converts them with `fn map_to_multimap()` ([packages/nextclade/src/utils/map.rs](../../packages/nextclade/src/utils/map.rs)) into the `MultiMap` that `bio::io::gff::Record` stores
- `multimap::MultiMap<K, V, S = RandomState>` is a hash map whose seed differs for each instance, so the rust-bio GFF writer iterates the attributes of each row in a different order

## Fix options

- **Write rows directly**: format the 9 columns of each row in Nextclade and keep the `IndexMap` order of the attributes, as the TODO in `fn Gff3Writer::write_record()` proposes. This drops the rust-bio GFF writer from the output path
- **Fixed hasher**: build the `MultiMap` with a deterministic hasher. The order is then stable between runs, but it still differs from the order of the input annotation

## Validation

- Unit test of the writer: a feature with several attributes gives the attributes in the order of the input annotation
