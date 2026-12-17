## Sequence data

Nextclade CLI: Positional argument(s) or `stdin` if no positional arguments provided.

Nextclade Web: accepted in "Provide sequences" drag & drop box. A remote URL is also accepted in `input-fasta` URL parameter.

Accepted formats: [FASTA](https://en.wikipedia.org/wiki/FASTA_format).

A set of viral nucleotide sequences to be analyzed. Also referred to as [query sequences](../terminology.md#query-sequence).
These sequences must use a DNA alphabet (`U`/Uracil is not accepted at the moment).
However, ambiguous [IUPAC characters](https://www.bioinformatics.org/sms/iupac.html) are allowed.

Note: each id must start with `>`, plain text without header is not accepted.

Nextclade also analyzes a record whose header line is `>` alone. The results report its name as empty. The [tree](../output-files/06-tree.md) and the [genome annotation](../output-files/07-genome-annotations.md) outputs need a name for each sequence, so they name such a sequence `unnamed-<index>`, where `<index>` is the 0-based position of the sequence in the input, as in the `index` column of the results.

Nextclade skips comment lines, which start with `;` or `#`, anywhere in the file. When you provide several files, each file can start with a block of comment lines.

Nextclade accepts Unix and Windows line ends, and a UTF-8 byte-order mark at the start of each file. Nextclade CLI needs UTF-8 text, and Nextclade Web detects the encoding of each file.

> 💡 Nextclade CLI supports file compression and reading from standard input. See section [Compression, stdin](./compression) for more details.
