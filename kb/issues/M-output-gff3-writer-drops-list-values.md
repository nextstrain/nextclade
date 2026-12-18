# GFF3 output keeps only the first value of each attribute

## Problem

The GFF3 annotation output (`--output-annotation-gff` in Nextclade CLI, `nextclade.gff` in the exports of Nextclade Web) writes only the first value of an attribute that has several values. Probe with a CLI build on the SARS-CoV-2 `proteins` dataset: the input `Dbxref=GenBank:YP_009724390.1,GeneID:43740568` is written as `Dbxref=GenBank:YP_009724390.1`. In the dataset annotations of `nextclade_data`, 10 rows of SARS-CoV-2 `wuhan-hu-1/proteins` (`Dbxref`) and 7 rows of HIV-1 `hxb2` (`experiment`) lose values.

## Code

- `fn Gff3Writer::write_record()` in [packages/nextclade/src/io/gff3_writer.rs](../../packages/nextclade/src/io/gff3_writer.rs) writes through the rust-bio 1.3.1 GFF writer, which formats one value per attribute key
- The same path causes the random attribute order of [N-output-gff3-attribute-order-random.md](N-output-gff3-attribute-order-random.md)

## Fix

- Write each row in Nextclade or in a shared GFF3 writer: all values of a list joined with `,`, commas inside a value escaped as `%2C`, attributes in the order of the input. This fixes the random order too

## Validation

- Unit test of the writer: an attribute with two values gives both values, in order
