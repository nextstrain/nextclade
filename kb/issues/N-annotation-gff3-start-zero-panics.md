# GFF3 start coordinate 0 panics in a debug build

## Problem

A feature row with start `0` makes a debug build of Nextclade panic with an integer underflow (probe with a CLI build). In a release build the subtraction wraps instead; this follows from the code and was not run. A `##sequence-region` line with start `0` reaches the same subtraction. GFF3 coordinates are 1-based, so start `0` is invalid input and needs an error with its line number.

## Code

- [packages/nextclade/src/io/gff3_reader.rs](../../packages/nextclade/src/io/gff3_reader.rs), line 116: `start - 1` on the row start
- [packages/nextclade/src/features/feature_tree.rs](../../packages/nextclade/src/features/feature_tree.rs), line 159: `start - 1` on the `##sequence-region` start

## Fix

- Parse coordinates as nonzero integers and report start `0` as an error that names the line and the field

## Validation

- Unit test: a row with start `0` and a `##sequence-region` line with start `0` give errors, and a row with start `1` reads
