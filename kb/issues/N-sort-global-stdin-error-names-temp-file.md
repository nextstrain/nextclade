# `nextclade sort --global` errors name a temporary file instead of standard input

## Problem

`nextclade sort --global` reads its input twice. For standard input it first copies the data to a temporary file and then reads that file. A reader error, such as `Line 3 of file '/tmp/.tmpXXXX' is not valid UTF-8 text`, then names the temporary path, which the user never gave and which is deleted after the run.

## Code

- Copy of standard input to a temporary file: [packages/nextclade-cli/src/cli/nextclade_seq_sort.rs#L634-L662](../../packages/nextclade-cli/src/cli/nextclade_seq_sort.rs#L634-L662)
- Input name from the path: [packages/nextclade/src/io/fasta.rs#L236-L242](../../packages/nextclade/src/io/fasta.rs#L236-L242)

## Fix direction

Keep the display name `standard input` for the temporary copy and pass it to the reader together with the path.
