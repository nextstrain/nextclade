## 3.31.0

### Nextclade CLI and Nextclade Web: input sequences

- **Comment lines in FASTA files**: Nextclade failed with the error "Expected character '>' at record start" on FASTA files that begin with lines starting with `;`. Nextclade now skips comment lines, which start with `;` or `#`, anywhere in the file. Before, a comment line inside a record, or at the start of the second of several input files, added its letters to the sequence before it. See [#1866](https://github.com/nextstrain/nextclade/issues/1866)
- **Sequences lost after an unnamed first record**: when the first record of the input had an empty header line (`>` alone), Nextclade analyzed no sequences and reported no error. Nextclade now reads every record, also records without a name
- **Sequences without a name in the tree and the genome annotation**: a sequence whose header line is `>` alone got an empty ID in the GFF3 and TBL outputs, which GFF3 does not allow, and an empty name in the tree. Nextclade now names such a sequence `unnamed-<index>` in these outputs, with its 0-based index in the input, and "Show on tree" in Nextclade Web finds it. The other results keep its name empty
- **Byte-order mark and encoding errors in Nextclade CLI**: Nextclade CLI rejected FASTA files that start with a UTF-8 byte-order mark, with the error "Expected character '>' at record start". Nextclade CLI now ignores the mark at the start of each input file. Input that is not valid UTF-8 text failed with the error "stream did not contain valid UTF-8", which named neither the file nor the line. The error now names both and says how to convert the input to UTF-8

### Nextclade CLI and Nextclade Web: tree

- **Labels for query sequences**: in datasets that show a metadata field as the default tip label, such as `strain`, the tips of query sequences had no label until you selected "Sample Name". Nextclade now writes the name of each query sequence into that field, so query sequences have labels in the default view. If no node of the reference tree has the field, Nextclade removes this default with a warning, and the tree shows sequence names. In Nextclade Web, the panels that open when you hover over or click a tip show the node name below the label only when the two differ. See the [documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/input-files/04-reference-tree.html#default-tip-label)

### Nextclade Web: main page and About page

- **Footer**: the footer no longer stays at the bottom of every page, where it covered the lower part of the cards on short screens. The main page and the About page now end with a footer that scrolls with the page. It lists the supporters of Nextstrain and the NIH grant, and states that Nextclade is part of the SIB portfolio of open databases and software tools
- **Version details**: click the version number under the "Nextclade" title to see the version, commit, build, and branch of the app, with a link to the release notes. Before, the footer showed these details

## 3.30.0

### Nextclade CLI and Nextclade Web: recombination detection (experimental)

Nextclade can now flag putative recombinant regions: parts of a sequence that differ strongly from its nearest relative on the reference tree, a typical sign of recombination between distant lineages. Nextclade Web marks these regions in purple in the sequence view and shows their length in the new "Rec." column. The JSON, CSV and TSV results list them, so that you can check or mask them.

Detection runs for the datasets that enable it. In Nextclade CLI, you can turn it on or off for a run with `--with-recombination` and `--without-recombination`. See the [documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/algorithm/08-recombination-detection.html) and [#1774](https://github.com/nextstrain/nextclade/pull/1774).

This is an experimental feature. Its settings, outputs and results can change in any release, including minor and patch releases, outside of the usual semantic versioning rules.

### Nextclade CLI and Nextclade Web: QC thresholds scaled with sequence length

Datasets can now scale the thresholds of the missing data, mixed sites and private mutations QC rules with the length of each sequence, so that a fragment of one gene is no longer judged by full-genome thresholds. Datasets without the new `lengthScaling` setting keep their scores. The new `qc.<rule>.lengthScaling.factor` columns in CSV and TSV results shift the columns after them. See the [documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/algorithm/06-quality-control.html#scaling-with-sequence-length) and [#1856](https://github.com/nextstrain/nextclade/pull/1856).

## 3.29.1

### Nextclade CLI and Nextclade Web: alignment

- **Fewer sequences rejected with "Unable to align"**: Nextclade 3.26.0 to 3.29.0 rejected some short sequences with the error "the sequence matches two distant parts of the reference", although they align correctly. Many human metapneumovirus amplicons were affected. This check is now off by default, so these sequences align again, as in Nextclade 3.25.0 and earlier. See [#1855](https://github.com/nextstrain/nextclade/pull/1855)
  - With the check off, a sequence made of two pieces from distant parts of the genome, for example two amplicons joined by a run of `N`, again gets one long deletion between the pieces
  - To turn the check on, set `--max-seed-chain-deletion-ratio` (for example to `10`) on the command line, or `maxSeedChainDeletionRatio` in `alignmentParams` of `pathogen.json`. Existing settings stay valid

### Nextclade Web: results table

- **Status icons next to long sequence names**: the status and duplicate icons next to a long sequence name no longer shrink. See [#1854](https://github.com/nextstrain/nextclade/pull/1854) and [#1853](https://github.com/nextstrain/nextclade/issues/1853)

## 3.29.0

### Nextclade Web: tree page

- **Branch length by mutation count**: the tree page embeds Auspice 3.2.0 (2026-10-29), up from 3.1.0. The new "Branch Length" select in the sidebar draws the tree by divergence or by the number of mutations between the root and each node: nucleotide mutations of the genome, or amino acid mutations of one CDS. It lists the CDSs that have at least one mutation on the tree. The private mutations of your sequences count too. Deletions and missing bases (`N`) do not count, and a reversion counts as one more mutation. The scatter layout also offers the mutation counts as axes. See the [Auspice changelog](https://github.com/nextstrain/auspice/blob/db211cc6b44296d92529844502a95a3e68710449/CHANGELOG.md#version-320---20261029) and [#1847](https://github.com/nextstrain/nextclade/pull/1847)
- **Space after links in SVG figures**: in the text below an SVG figure, the text after a link lost the space before it, so a figure with the map named its source as "Natural Earth5.1.2". Each text line in the figure now starts at its first visible character. See [#1847](https://github.com/nextstrain/nextclade/pull/1847)

### Nextclade Web: start page

- **Reset button**: the "Reset" button of the dataset suggestions is enabled whenever there is a selected dataset or a suggestion result to clear. Before, it was enabled only when the suggestion found matching datasets, so a dataset that you selected yourself, or a suggestion without matches or with an error, could not be reset. See [#1848](https://github.com/nextstrain/nextclade/pull/1848)
- **No false alert at the end of a suggestion**: when the dataset suggestion finished, the red "No matching datasets" alert showed for a moment before the matching datasets appeared. The suggestion now shows its result only after it has all of it. See [#1850](https://github.com/nextstrain/nextclade/pull/1850)

### Nextclade Web: layout

- **Menus and popups on phones**: on phones, the examples menu, the language menu and the navigation menu stay inside the screen, and long dataset paths in the examples menu wrap. Help popups open below or above their button and scroll when their text is long. The dataset version menu shows the full release dates. The navigation menu button has a name for screen readers. See [#1848](https://github.com/nextstrain/nextclade/pull/1848)

## 3.28.0

### Nextclade Web: results table

- **Style of the tree colors of clades**: Settings > Tree sets how the results table shows the tree colors of clades and clade-like values, such as the Pango lineage: as a circle before the value, as before, as a pale badge with a border in the tree color, or not at all. The text of a badge stays dark on every tree color, so that it stays legible. A click on a circle or on a badge shows the value on the tree. The tooltips of the circles and badges say where to change the style. See [#1843](https://github.com/nextstrain/nextclade/pull/1843)
- **Separate zoom settings**: the tree button of a sequence name and the circle or badge of a clade have separate settings for whether a click zooms the tree, because one selects a sequence and the other filters the tree to many sequences. The tree buttons keep your current setting, and the clade buttons start with the tree keeping its zoom. See [#1843](https://github.com/nextstrain/nextclade/pull/1843)

## 3.27.0

### Nextclade Web: results table

- **Tree colors of clades**: the results table draws a small circle before each clade and each clade-like value, such as the Pango lineage, in the color that the tree page gives to that value. A click on the circle opens the tree filtered to the value. Shift+click adds the value to the filter, and Alt+click inverts the zoom setting for one click. See [#1834](https://github.com/nextstrain/nextclade/pull/1834)
- **Aligned and highlighted tree buttons**: the tree button of each sequence sits at the right end of the name cell, so the buttons of all rows form one column. A button is highlighted while the tree page selects its sequence, after a click or a Shift+click on the button, and while the sequence matches the filters that you set on the tree page, such as a filter by clade, by name or by mutation. See [#1835](https://github.com/nextstrain/nextclade/pull/1835)

### Nextclade Web: tree page

- **Tips at the far end of the tree**: since 3.26.0, the rectangular and scatter layouts cut off the sequences with the largest divergence, such as recombinants on a long branch, while a branch label such as a clade label was near the root. These sequences had no tip circles, and the ends of their branches were missing. The Auspice 3.0.0 upgrade ([#1795](https://github.com/nextstrain/nextclade/pull/1795)) moved the clip area of the tree left to make room for these labels, but did not make it wider, so its right edge moved left by the width of the labels. The clip area now keeps its right edge 15 pixels past the tips, as in Auspice. See [#1839](https://github.com/nextstrain/nextclade/pull/1839)

## 3.26.0

### Nextclade Web: tree page

The tree page embeds Auspice 3.1.0 (2026-10-15), up from 2.67.0 (2025-11-03), and gains many of Auspice's controls. See the [tree page documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/nextclade-web/phylogenetic-tree-view.html) for details.

- **Auspice 3.1.0**: tip labels stay inside the tree, also when you zoom into a clade, and the tree controls work with the keyboard. SVG figures contain the tip labels and the diversity chart, write the legend and the caption as text that vector editors such as Inkscape and Illustrator can edit, and embed the Lato font, so that they look the same on every computer. Long legends use one column where they fit and scroll when they overflow. See the [Auspice changelog](https://github.com/nextstrain/auspice/blob/c3122c404328a89888a332d12f638a6ac28e2364/CHANGELOG.md#version-310---20261015) for the versions from 2.68.0 to 3.1.0, and [#1795](https://github.com/nextstrain/nextclade/pull/1795), [#1830](https://github.com/nextstrain/nextclade/pull/1830)
- **Panel layout as in Auspice**: the tree, the map and the diversity chart have Auspice's sizes, so the top of the next panel shows below the tree. While the map is shown, the "Display" control in the sidebar places the tree and the map side by side ("grid") or one below the other ("full"). The sidebar has Auspice's width. On windows of 780 pixels or narrower it starts closed, and opens over the panels and darkens them. See [#1831](https://github.com/nextstrain/nextclade/pull/1831)
- **Map of added coordinates**: metadata with `latitude` and `longitude` columns shows a map of the sequences, which the Map section of the sidebar turns off and on. The map draws the country outlines, borders and names of [Natural Earth](https://www.naturalearthdata.com/) from files that Nextclade Web serves itself, so it sends no request to another server. Samples at different coordinates stay apart, and rows with empty coordinates are skipped. SVG figures that contain the map give Natural Earth as the source of the map. Browsers without WebGL cannot draw the map, and Nextclade Web shows a message about it when you add coordinates. See [#1830](https://github.com/nextstrain/nextclade/pull/1830), [#1831](https://github.com/nextstrain/nextclade/pull/1831)
- **Second tree**: in an analysis of several datasets with more than one tree, the "Second tree" select draws another tree next to the viewed one, with lines between tips of the same name, to compare where samples are placed. Tips link only when their names are the same, for example when you name the segment sequences of a sample alike. A coloring by genotype colors both trees when they have the same genome annotation. See [#1830](https://github.com/nextstrain/nextclade/pull/1830), [#1831](https://github.com/nextstrain/nextclade/pull/1831)
- **Stream trees**: the "Show streamtrees" toggle draws each labeled clade as a stream: the density of its visible sequences along the divergence axis, divided by the current coloring. With the default filter, the streams show how your sequences spread over the clades. See [#1830](https://github.com/nextstrain/nextclade/pull/1830)
- **From the results to the tree**: a tree button at the end of each sequence name in the results table opens the tree filtered to that sequence. Shift+click adds the sequence to the selected sequences. A setting controls whether the tree zooms to the selected sequences, and Alt+click inverts this setting for one click. A click on a nucleotide or amino acid mutation in the sequence view opens the tree colored by the genotype at that position. See [#1830](https://github.com/nextstrain/nextclade/pull/1830), [#1832](https://github.com/nextstrain/nextclade/pull/1832)
- **More sidebar controls**: "Explode Tree By" splits the tree into subtrees where an attribute changes along a branch, for example one subtree per clade, and "Entropy" shows or hides the diversity chart. Shift+click a value in the legend to change the colors of the current coloring. The sidebar is also available in Chinese. See [#1795](https://github.com/nextstrain/nextclade/pull/1795), [#1797](https://github.com/nextstrain/nextclade/pull/1797)
- **Your metadata on the tree**: "Add metadata" in the sidebar, or a drop of files on the tree, adds the columns of CSV or TSV files as colorings and filters. The first column holds the sequence names, as in the input FASTA file. Node-data JSON files of Augur also work. The data stays in your browser. To use an Excel sheet, save it as a CSV or TSV file. See [#1797](https://github.com/nextstrain/nextclade/pull/1797)
- **Kept view**: the tree keeps its coloring, filters, zoom and added metadata while you visit other pages, until the next analysis. See [#1797](https://github.com/nextstrain/nextclade/pull/1797)
- **Downloads**: a new "NWK" button downloads the tree with the analyzed sequences placed onto it, in Newick format. The "JSON" and "NWK" buttons download the same files as the export page. The text below SVG figures lists the Nextclade dataset, the Nextclade version and the publications to cite. On narrow screens, the downloads are in one "Download" menu. See [#1797](https://github.com/nextstrain/nextclade/pull/1797)
- **During the analysis**: while the tree is expected, the tree page shows the stage of the analysis. Before, it showed the message that the dataset has no reference tree. For a dataset without a reference tree, the page gives the name of the dataset, lists the available results and explains how to use a custom reference tree. After all sequences are analyzed, the navigation bar shows "Building tree", so that large runs no longer look stalled. Before, it showed "Analyzed N/N". See [#1794](https://github.com/nextstrain/nextclade/pull/1794)
- **No time view for trees with dated reference nodes**: some reference trees, such as the one of the West Nile virus dataset, have a date on every node. The time view of these trees left out the analyzed sequences, which have no dates. The tree page now shows them by divergence only, without the time view, the clock layout and the date controls. See [#1830](https://github.com/nextstrain/nextclade/pull/1830)

### Nextclade Web: analysis and exports

- **Internal errors fail one sequence**: when the analysis engine runs out of browser memory or stops on an internal error, only the sequence that was analyzed at that time fails, with an error message that states the cause, for example "Nextclade Web ran out of browser memory while allocating 2.4 GiB". Nextclade Web replaces the broken worker and continues with the other sequences, and stops the analysis after the fourth internal error of a run, because repeated internal errors indicate a problem that is not specific to one sequence. An internal error during an export fails only that export. Before, Nextclade Web stopped the whole analysis with an unclear message such as `RuntimeError: unreachable`, and later calls could run on the broken engine. See the [errors and warnings documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/output-files/errors-and-warnings.html), [#1805](https://github.com/nextstrain/nextclade/pull/1805), [#1806](https://github.com/nextstrain/nextclade/pull/1806)
- **Large alignment bands**: sequences that need a large nucleotide alignment band, for example some mpox sequences, stopped the analysis with `RuntimeError: unreachable`, because the alignment matrix was copied once while it was created. Without the copy, the peak memory of an alignment drops from 9 to 5 bytes per band cell. When the memory for an alignment matrix still cannot be allocated, the sequence gets an error and the analysis continues. Results of Nextclade CLI do not change. See [#1800](https://github.com/nextstrain/nextclade/pull/1800)
- **Free memory after very large alignments**: the memory of an analysis worker grows to fit its largest alignment, and the browser cannot take it back while the worker runs. After some mpox sequences, a worker kept several GiB until the end of the run, and the browser tab could crash. Nextclade Web now replaces a worker whose memory grew above 1 GiB after its current sequence. Results do not change. See [#1808](https://github.com/nextstrain/nextclade/pull/1808)
- **Failed sequences in exports**: the CSV, TSV, JSON and NDJSON results of a dataset, also in the archive, now contain the sequences whose analysis failed, with their error message, as the Nextclade CLI outputs do. In a run with several datasets, a failed sequence is in the files of the dataset that Nextclade selected for it. Sequences without a dataset stay in the export of unclassified sequences. See [#1803](https://github.com/nextstrain/nextclade/pull/1803)

### Nextclade Web: layout and security

- **Phones, tablets and laptops**: the pages of Nextclade Web fit small screens. See [#1796](https://github.com/nextstrain/nextclade/pull/1796)
  - The navigation bar stays in one row and does not cover the page. Its breadcrumbs scroll sideways when they do not fit, and the analysis status keeps its room on laptop screens
  - Below 1200 pixels, the navigation menu contains the forum, Docker and GitHub links, which were not reachable before
  - The start page scrolls, so that the Run button and the dataset card stay reachable
  - Below 992 pixels, the dataset page shows the selected dataset and the Run button below the dataset list
  - Tabs, dataset search, dates and version badges, wide tables in dataset descriptions, the export page, the about page and the footer fit phone screens
  - On narrow screens, the row with the tree filters and the download buttons moves above the tree
  - Screen readers no longer announce the citation button as disabled
- **DOMPurify**: the copy of DOMPurify that Auspice includes to remove unsafe HTML from dataset descriptions is updated from version 2.5.8 to 3.4.16, which fixes known sanitizer bypasses ([GHSA-36jr-mh4h-2g58](https://github.com/advisories/GHSA-36jr-mh4h-2g58), [GHSA-w5hq-g745-h8pq](https://github.com/advisories/GHSA-w5hq-g745-h8pq)). See [#1795](https://github.com/nextstrain/nextclade/pull/1795)

### Analysis: Nextclade CLI and Nextclade Web

- **`alignmentPreset` in `pathogen.json` takes effect**: Nextclade used the `default` preset unless the `--alignment-preset` CLI argument was given, although the documentation describes the field and some datasets set it. Both Nextclade CLI and Nextclade Web now apply the preset of the dataset. `--alignment-preset` replaces it, and alignment parameters set in `pathogen.json` or as CLI arguments still override the values of the preset. Results change for `community/itps/orov/L/refseq`, `community/itps/zikav`, `community/masphl-bioinformatics/hav/vp1-2b-junction` and `community/masphl-bioinformatics/hav/whole-genome`. See the [sequence alignment documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/algorithm/01-sequence-alignment.html), [#1810](https://github.com/nextstrain/nextclade/pull/1810)
- **Seed chains that link distant parts of the reference**: some sequences match two distant parts of the reference, for example an mpox sequence from the inverted terminal repeats, which matches both ends of the genome. Nextclade aligned such a sequence with one deletion of almost the whole genome and good quality, and needed several GiB of memory, which crashed Nextclade Web. Such a sequence now gets an error before the alignment. The error message gives both parts of the reference and the implied deletion. Results of other sequences do not change. Two parameters control the check, and the `short-sequences` preset turns it off. See [#1801](https://github.com/nextstrain/nextclade/pull/1801)
  - `--max-seed-chain-deletion-ratio` (`maxSeedChainDeletionRatio` in `alignmentParams`, default 10): the largest deletion between two successive seeds, as a multiple of the query length
  - `--min-seed-chain-part-cover` (`minSeedChainPartCover` in `alignmentParams`, default 0.2): the smallest fraction of the seed length that each part of the chain must hold for the sequence to be rejected
- **Warning when the alignment band may limit the alignment**: Nextclade warns when the nucleotide alignment touches the boundary of the band and no wider band can be tried, because the wider band exceeds the band area limit or does not fit into memory, or because all retries are used while the score still rises. Before, Nextclade kept such an alignment without a message. The warning is in the `warnings` column of TSV and CSV outputs, the `warnings` array of JSON and NDJSON outputs, the tooltip of the sequence name in Nextclade Web, and the console output of Nextclade CLI. See the [errors and warnings documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/output-files/errors-and-warnings.html), [#1800](https://github.com/nextstrain/nextclade/pull/1800)
- **Message when the alignment band exceeds the limit**: the message described a query much shorter than the reference as similar in length. It now describes short queries separately, with causes such as seed matches in distant repeated regions of the reference, and gives both ways to raise the limit: `--max-band-area` and `alignmentParams.maxBandArea` in `pathogen.json`. See [#1800](https://github.com/nextstrain/nextclade/pull/1800)
- **Reverse-complement warning**: the warning for a reverse-complemented sequence was missing for datasets without a genome annotation. Nextclade now reports it for all datasets. See [#1800](https://github.com/nextstrain/nextclade/pull/1800)
- **Invalid regular expressions in `aaMotifs`**: Nextclade compiles the regular expressions of `aaMotifs` in `pathogen.json` once, when the dataset loads. An invalid one, for example `N[^P` with an unclosed character class, gives an error message that contains the `aaMotifs` entry and the expression. Before, Nextclade CLI crashed with a backtrace and Nextclade Web aborted while it loaded the dataset. Results for valid datasets do not change. See [#1802](https://github.com/nextstrain/nextclade/pull/1802)
- **Sequence names in the Newick tree**: names with whitespace, brackets, quotes, colons, semicolons or commas, such as `OV950637 (XL)` in the SARS-CoV-2 reference tree, are now written in single quotes, for example `'OV950637 (XL)'`, with each single quote in the name doubled, as the Newick format requires. Tree tools read such unquoted names as Newick syntax or rejected the file. Other names do not change. See the [tree output documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/output-files/06-tree.html), [#1798](https://github.com/nextstrain/nextclade/pull/1798)

### Nextclade CLI: errors and outputs

- **Write errors of output files**: `nextclade run`, `nextclade sort` and the other commands no longer crash when an output file cannot be written, for example on a full disk. They end with exit code 1 and an error message with the file path, or standard output, and the cause that the operating system reports. This includes CSV, TSV, TBL and GFF3 outputs, whose errors lost their cause or, for GFF3, went unnoticed. When one output fails at the end of `nextclade run` or `nextclade sort`, the other outputs, including the tree outputs, are still completed, and the errors of all outputs are reported. A command that stops early, for example after an error in an input file, warns about each incomplete or missing output. See [#1821](https://github.com/nextstrain/nextclade/pull/1821)
- **Closed output pipe**: commands that print data, such as `nextclade dataset list | head`, crashed when the reader stopped early. They now end quietly with exit code 0, as standard Unix tools do. Outputs written to standard output with `-`, for example `nextclade run --output-fasta - sequences.fasta | head`, no longer end with an error. Nextclade then stops writing to standard output and still writes all other outputs, for example `--output-tsv results.tsv`. `nextclade sort` does the same for `--output-results-tsv -` and the table of `--verbose`. See [#1821](https://github.com/nextstrain/nextclade/pull/1821)
- **Results JSON on standard output**: `nextclade run --output-json -` printed the results JSON twice, and now prints it once. An error while writing the results JSON crashed the command, and now ends it with an error message. See [#1821](https://github.com/nextstrain/nextclade/pull/1821)
- **Read errors of input files**: when an input file cannot be read, for example a truncated or damaged `sequences.fasta.gz`, the error message contains the file path once, with the compression format and the cause. Before, it said "Filename: None". See [#1825](https://github.com/nextstrain/nextclade/pull/1825)
- **Read errors of `--input-pathogen-json`**: with `--input-ref`, `nextclade run` ignored a `--input-pathogen-json` file that it could not read, for example a missing or damaged file, and used the default pathogen settings without a message, so the QC and analysis settings could differ from the file. Nextclade now ends with an error message that contains the file path. See [#1826](https://github.com/nextstrain/nextclade/pull/1826)
- **Parse errors of `pathogen.json` and the minimizer index**: when `pathogen.json` of a dataset or of `--input-pathogen-json`, or the minimizer index of `nextclade sort`, cannot be parsed, the error message contains the file path, as the errors of the other dataset files do. See [#1828](https://github.com/nextstrain/nextclade/pull/1828)
- **`--jobs 0` is an error**: `--jobs` now requires 1 or more. With 0, `nextclade run` failed with the unclear error "When sending a FastaRecord" and left empty output files, and `nextclade sort` crashed. See [#1820](https://github.com/nextstrain/nextclade/pull/1820)

### Nextclade CLI: `nextclade sort`

- **Errors**: `nextclade sort` no longer crashes when it cannot read an input file or create an output file, and ends with an error message and exit code 1. See [#1821](https://github.com/nextstrain/nextclade/pull/1821)
- **`--global` with sequences from standard input**: `--global` reads the sequences twice, once to find the best datasets and once to write the outputs. With sequences from standard input, the second read found nothing and the outputs were empty. Nextclade now copies standard input into a temporary file and reads that file both times. See [#1824](https://github.com/nextstrain/nextclade/pull/1824)
- **Summary of `--global --verbose`**: the "Suggested datasets" summary now follows the per-sequence table, as without `--global`. See [#1823](https://github.com/nextstrain/nextclade/pull/1823)
- **Dataset counts of `--verbose`**: the "Suggested datasets" summary counted the first sequence of each dataset twice, so "Num. seq", the total and "Percent" were wrong, and the percentages were too low for datasets with many sequences. With `--all-matches`, the total counted each pair of a sequence and a matching dataset. The summary now counts each sequence once for each of its datasets and once in the total. With `--all-matches`, the percentages can add up to more than 100%. See [#1822](https://github.com/nextstrain/nextclade/pull/1822)

### Nextclade CLI: network and security

- **Network options for `nextclade run`**: `nextclade run` now takes the network options of `nextclade dataset get` and uses them when it downloads a dataset with `--dataset-name`: `--proxy`, `--proxy-user`, `--proxy-pass`, `--extra-ca-certs`, and the new `--proxy-pass-file` and `--http-timeout`. Each option can also be set with an environment variable, and a command-line argument takes precedence over its variable. See [#1815](https://github.com/nextstrain/nextclade/pull/1815)
  - Variables: `NEXTCLADE_PROXY`, `NEXTCLADE_PROXY_USER`, `NEXTCLADE_PROXY_PASS`, `NEXTCLADE_PROXY_PASS_FILE`, `NEXTCLADE_EXTRA_CA_CERTS`, `NEXTCLADE_HTTP_TIMEOUT`
  - A variable set to an empty value, for example `NEXTCLADE_PROXY=` from `${VAR:-}` in a container configuration, counts as not set
  - Nextclade checks the values only when it downloads, so an invalid value does not stop a command that downloads nothing. An invalid value, including one that is not valid UTF-8 text, gives an error message that contains both the option and the variable
  - Other users of the machine can see command-line arguments, so Nextclade warns when `--proxy-pass` gives a password. Use `NEXTCLADE_PROXY_PASS` or `--proxy-pass-file <PATH>` (one trailing newline is removed) instead. When one password option is an argument and the other a variable, the argument takes precedence. Two arguments, or two variables, are an error when Nextclade downloads. `--help` does not print the values of the proxy variables
- **Proxy settings and download timeout**: see [#1815](https://github.com/nextstrain/nextclade/pull/1815)
  - With `--proxy`, hosts in `NO_PROXY` (or `no_proxy`) are reached directly
  - `--proxy` and `NEXTCLADE_PROXY` accept a proxy without a scheme, for example `10.0.0.1:3128`, as an HTTP proxy
  - `--proxy-user`, `--proxy-pass` and `--proxy-pass-file` apply only to a proxy given with `--proxy` or `NEXTCLADE_PROXY`. For a proxy from `HTTPS_PROXY`, `HTTP_PROXY` or `ALL_PROXY`, Nextclade warns, and the credentials belong in the URL of that variable, for example `http://user:password@proxy.example.com:3128`. Nextclade checks these options for every download, so for example a user without a password is always an error
  - Without `--proxy`, Nextclade uses `HTTPS_PROXY`, `HTTP_PROXY` and `ALL_PROXY` (upper or lower case) with `NO_PROXY`, and the system proxy settings on macOS and Windows when none of these is set. A variable set to an empty value counts as set, so `HTTPS_PROXY=` alone makes Nextclade connect directly. A value that is not valid UTF-8 text is an error when Nextclade uses the variable
  - Downloads are no longer cut off after 30 seconds. Each HTTP request may take up to 600 seconds, from connecting to the last byte. `--http-timeout <SECONDS>` or `NEXTCLADE_HTTP_TIMEOUT` changes the limit, and `0` disables it. The error message for a request over the limit contains the option
- **Server URL with a trailing slash**: `--server` accepts a URL that ends with `/`, for example `--server https://data.clades.nextstrain.org/v3/`. Before, Nextclade requested `https://data.clades.nextstrain.org/v3//index.json`, which some servers do not serve. See [#1819](https://github.com/nextstrain/nextclade/pull/1819)
- **Certificate decisions of the operating system**: Nextclade added its built-in copy of Mozilla's list of certificate authorities (CAs) to the CAs of the operating system, so it kept trusting CAs that Apple or Microsoft no longer trust. If downloads now fail with a certificate error on an outdated system, update its CA certificates (for example the `ca-certificates` package on Linux), or add the missing CA with `--extra-ca-certs`. See [#1816](https://github.com/nextstrain/nextclade/pull/1816)
  - macOS and Windows: the operating system alone decides which CAs to trust
  - Linux and other Unix systems except macOS: Nextclade trusts the system certificate store, and uses the built-in Mozilla list only when the system has no usable CA certificates, for example in the `scratch` Docker image. When `SSL_CERT_FILE` is set, or `SSL_CERT_DIR` is set to a directory, but they provide no usable CA certificates, Nextclade stops with an error. An `SSL_CERT_DIR` that is not a directory, such as an empty value, counts as not set
  - A file given with `--extra-ca-certs` that contains no certificates or an invalid one gives an error message that contains the file path
- **TLS and network libraries**: rustls is updated to 0.23.46, which fixes [RUSTSEC-2026-0285](https://rustsec.org/advisories/RUSTSEC-2026-0285.html) and [RUSTSEC-2026-0349](https://rustsec.org/advisories/RUSTSEC-2026-0349.html). bytes, crossbeam-epoch and time are updated to versions that fix published advisories, and reqwest to a newer version. See [#1812](https://github.com/nextstrain/nextclade/pull/1812)
- **Extraction of dataset archives**: `nextclade dataset get --output-dir` protects against crafted archives from a compromised or impersonated dataset server. See [#1813](https://github.com/nextstrain/nextclade/pull/1813), [#1829](https://github.com/nextstrain/nextclade/pull/1829)
  - It extracts only the regular files at the root of the archive and ignores all other entries, such as directories and paths that point outside of the output directory
  - It rejects archives with symbolic links, with file names that Windows does not allow (such as `aux.txt` or names with `:`), or with more than 10 000 entries, and stops when the unpacked archive exceeds 1 GiB
  - It deletes an existing file or symbolic link of the same name before it creates the extracted file, so symbolic links in the output directory no longer redirect the extracted files
  - The zip library is updated from 7.0.0 to 9.0.5, and `rust_xlsxwriter` from 0.92.2 to 0.101.0, which uses the same zip version. Older zip versions are affected by [RUSTSEC-2026-0367](https://rustsec.org/advisories/RUSTSEC-2026-0367.html), [RUSTSEC-2026-0368](https://rustsec.org/advisories/RUSTSEC-2026-0368.html) and [RUSTSEC-2026-0369](https://rustsec.org/advisories/RUSTSEC-2026-0369.html) in their extraction functions, which the old extraction used and the new one does not

### Nextclade CLI: release files

- **Verifiable release downloads**: release pages include a `SHA256SUMS` file with the SHA-256 checksums of all executables, and a GitHub build provenance attestation for each executable, to check that a download is complete and that the Nextclade release workflow on GitHub built it. See the [installation documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/nextclade-cli/installation/standalone.html), [#1814](https://github.com/nextstrain/nextclade/pull/1814)
- **Linux glibc executables in minimal container images**: `nextclade-x86_64-unknown-linux-gnu` and `nextclade-aarch64-unknown-linux-gnu` needed `libgcc_s.so.1`, which minimal glibc images such as `gcr.io/distroless/base` do not have. The executables now contain the necessary code of this library. See [#1799](https://github.com/nextstrain/nextclade/pull/1799)

## 3.25.1

### Nextclade CLI: distrust compromised eMudhra certificate authorities

In October 2026 the private keys of several eMudhra intermediate certificate authorities became public, so anyone can issue TLS certificates under them. Nextclade CLI no longer trusts certificates from these intermediates, and no longer trusts the root certificate "emSign ECC Root CA - G3" that cross-signed them. Before this change, an attacker who intercepts the connection could use such a certificate to impersonate the dataset server and serve modified datasets. The incident is tracked as [CVE-2026-111943](https://www.cve.org/CVERecord?id=CVE-2026-111943). See [emudhra.we-have-a-problem.com](https://emudhra.we-have-a-problem.com/) for details.

On Linux, Nextclade rejects certificates from the compromised intermediates itself. The root "emSign ECC Root CA - G3" is removed from the built-in CA list of Nextclade, but Nextclade uses the system certificate store when the system has one, so update the CA certificates of the system (for example the `ca-certificates` package) to remove that root there too. On macOS and Windows, the certificate verifier of the operating system decides, so keep the operating system up to date.

## 3.25.0

### Alignment: optional penalty for deletions that enter a CDS

The new alignment parameter `penaltyGapEnterCds` (CLI argument `--penalty-gap-enter-cds`) adds a penalty to a deletion that extends from a position outside of all CDSs into a CDS.

The codon-aware gap penalties apply only where a gap starts. Without the new penalty, an ambiguous deletion just before a CDS can be placed over the first bases of the CDS, depending on `gapAlignmentSide`, and remove the start codon of a forward-strand CDS, for example. The effect of the penalty depends on its value:

- 1 or more: ambiguous deletions stay outside of the CDS
- above `penaltyGapOpenInFrame` minus `penaltyGapOpen`: a deletion that cuts into a CDS also costs more than an in-frame deletion inside of the CDS

The default is 0, so results do not change unless a dataset or a CLI argument sets the parameter. See the [alignment documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/algorithm/01-sequence-alignment.html) for details.

### Warning for a lost start codon

Nextclade now warns when the reference CDS starts with `ATG` and the first codon of the query sequence is different, for example `ATA`, or `-TG` when a deletion removes part of the start codon. Before, a lost start codon was visible only as an `X` or a deletion at the first position of the translation.

The warning is in the `warnings` column of TSV and CSV outputs, in the `warnings` array of JSON and NDJSON outputs, and in the tooltip of the sequence name in Nextclade Web.

There is no warning in these cases:

- the first codon of the query contains `N` or ambiguous nucleotides, or is not sequenced
- the CDS continues the reading frame of the CDS before it, so its first codon is not a start codon. This is the case for a mature peptide of a polyprotein that the genome annotation lists as a separate CDS, for example HIV-1 `p7` or dengue `E`

See the [errors and warnings documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/output-files/errors-and-warnings.html) for details.

### Documentation: meaning of `gapAlignmentSide`

The documentation of `gapAlignmentSide` described the opposite of the actual behavior. `left` (the default) moves the aligned bases to the left and places ambiguous gaps at their 3'-most position. `right` places ambiguous gaps at their 5'-most position. The behavior does not change.

### Nextclade Web: collapsible sidebar on tree and export pages

The sidebar of the tree and export pages can now be hidden and shown again with a tab on its edge. On wide screens, the sidebar sits next to the page content and Nextclade Web remembers whether it is open. On narrow screens, the sidebar opens over the page content, and closes on Escape or on a click outside of it. The tree page no longer requires a minimum window width of 1080 px. See [#1782](https://github.com/nextstrain/nextclade/pull/1782), [#1784](https://github.com/nextstrain/nextclade/pull/1784), [#1787](https://github.com/nextstrain/nextclade/pull/1787) for details.

### Nextclade Web: larger tree view

The tree now fills the available height of the page. The active filters, the GISAID attribution, the download buttons and the zoom buttons share one row above the tree, and the entropy chart below the tree is shorter. Branch labels near the root of the tree and axis labels at the edges are no longer cut off. See [#1784](https://github.com/nextstrain/nextclade/pull/1784) for details.

### Nextclade Web: download tree JSON from the tree page

A new "JSON" button next to the "SVG" button on the tree page downloads the tree with the analyzed sequences placed onto it, in Auspice JSON format. This is the same `nextclade.auspice.json` file as on the export page. See [#1785](https://github.com/nextstrain/nextclade/pull/1785) for details.

## 3.24.0

### Mutation pattern detection

Dataset authors can now define named mutation patterns in the new `mutationPatterns` field of `pathogen.json`, to report signatures of mutational processes such as ADAR RNA editing or APOBEC3 cytosine deamination. A pattern selects private nucleotide substitutions by substitution type (IUPAC codes supported) and by optional sequence context motifs (e.g. `T(C)W`), optionally on both strands. A pattern can also report dense clusters of its matches, using its own sliding window and cutoff, independent from the `qc.snpClusters` rule. Pattern results are reported in the `mutationPatterns` field of JSON and NDJSON outputs and in the `mutationPatterns['<id>'].*` columns of CSV and TSV outputs. Mutation patterns do not affect QC scores. Private substitutions are computed relative to the nearest node on the reference tree, so patterns require a dataset with a reference tree. Datasets without `mutationPatterns` are unaffected. See [pathogen config documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/input-files/05-pathogen-config.html#nucleotide-mutation-pattern-detection-mutationpatterns), [#1767](https://github.com/nextstrain/nextclade/pull/1767), [#1780](https://github.com/nextstrain/nextclade/pull/1780) for details.

### Nextclade Web: mutation pattern markers

When the sequence view shows mutations relative to "Parent", Nextclade Web now marks each mutation pattern match with a triangle and each pattern cluster with a frame, in a separate lane per pattern. Hovering over a marker highlights the matches of that pattern across all rows. The mutations tooltip lists matches, counts per substitution type and cluster ranges for each pattern. See [#1767](https://github.com/nextstrain/nextclade/pull/1767), [#1780](https://github.com/nextstrain/nextclade/pull/1780) for details.

### Fix: last position missing in SNP cluster ranges

The `qc.snpClusters.clusteredSNPs` column of CSV and TSV outputs left out the last substitution of each cluster from the printed range, and printed single-position clusters as "empty range". Ranges now include the last position, consistent with other range columns and with the tooltip in Nextclade Web. See [#1767](https://github.com/nextstrain/nextclade/pull/1767) for details.

### Docker: supported Alpine versions

Docker images are now published for Alpine 3.24, and no longer for Alpine 3.18. Images are published for the following Alpine versions:

- 3.24: `:alpine3.24`, `:alpine`
- 3.23: `:alpine3.23`
- 3.22: `:alpine3.22`
- 3.21: `:alpine3.21`
- 3.20: `:alpine3.20`
- 3.19: `:alpine3.19`

See the full list of available tags and platforms on [Docker Hub](https://hub.docker.com/r/nextstrain/nextclade/tags).

### Docker: fix Debian 11 images

Debian 11 reached end of life and its package repositories moved to the Debian archive, which broke builds of the `:debian11` images. These images now build again and include the final Debian 11 security updates.

## 3.23.0

### Multi-reference datasets

Datasets can now include multiple reference sequences for auto-detection by `nextclade sort` and Nextclade Web. This enables reliable dataset suggestion for genetically diverse pathogens (e.g. enteroviruses) where no single reference sequence is close enough to all circulating lineages.

Dataset authors list additional reference FASTA files in the new [`minimizerIndex`](https://docs.nextstrain.org/projects/nextclade/en/stable/user/input-files/05-pathogen-config.html#multi-reference-dataset-suggestion-minimizerindex) field of `pathogen.json`. The detection fingerprint is built from the union of k-mers across all listed references. The suggestion score divides by the expected hits from a single reference, so adding references broadens the detection range without diluting scores.

Multi-reference detection is transparent: Nextclade Web suggestions, `nextclade sort` output format, alignment, mutation calling, and all analysis outputs are unchanged. Existing single-reference datasets are unaffected. The minimizer index is validated on load, rejecting malformed entries with clear errors. See [datasets documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/datasets.html#multi-reference-datasets), [#1771](https://github.com/nextstrain/nextclade/pull/1771).

## 3.22.0

### Nextclade Web: configurable Relative-to dropdown ordering

Dataset authors can now control the order and visibility of entries in the Nextclade Web "Relative to" dropdown via a new `ref_nodes.order` object in the reference tree JSON. This is a display-only setting and does not affect CLI output. See [reference tree documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/input-files/04-reference-tree.html), [#1779](https://github.com/nextstrain/nextclade/pull/1779).

### Fix: version comparison for dataset and minimizer index selection

Schema and algorithm versions were compared as strings, causing incorrect ordering when version components exceeded single digits (e.g. `3.10.0` sorted before `3.9.0`). Datasets or minimizer indexes could be rejected, mis-sorted, or silently downgraded. Version comparison now uses numeric parsing. See [#1769](https://github.com/nextstrain/nextclade/pull/1769).

### Fix: web update notification version check

The update-available notification in Nextclade Web compared version strings lexicographically, which could suppress or falsely trigger the update banner when version numbers crossed single-digit boundaries. The comparison now uses semver. See [#1770](https://github.com/nextstrain/nextclade/pull/1770).

### CI: GitHub Actions Node.js runtime update

GitHub Actions workflows now use the current Node.js runtime, replacing the deprecated Node 20 runtime. See [#1775](https://github.com/nextstrain/nextclade/pull/1775).

## 3.21.2

### Fix: phylogenetic placement of sequences with large internal deletions

Sequences with large internal deletions were placed near the root of the reference tree instead of near their true closest relatives. The nearest node distance metric treated node mutations at deleted positions as if the query had the reference allele, making the root appear closest because it has no mutations. Deleted positions are now treated as uninformative (like N) in the distance calculation, so they no longer bias placement toward or away from any node. See [#1765](https://github.com/nextstrain/nextclade/pull/1765).

## 3.21.1

### Fix: allow numeric keys in Auspice coloring scale

Auspice JSON v2 allows both string and numeric values as the first element of coloring scale entries. Nextclade previously only accepted strings, causing deserialization failures when loading Auspice JSONs with continuous colorings (e.g. `nextstrain.org/rsv/a/genome/6y`). Numeric scale keys are now accepted. See [nextstrain/rsv#129](https://github.com/nextstrain/rsv/issues/129), [#1764](https://github.com/nextstrain/nextclade/pull/1764) by @victorlin.

## 3.21.0

### Docker: arm64 multi-platform images

Docker images are now built for both amd64 and arm64 architectures. Pulling any Nextclade Docker image on an ARM64 host (Apple Silicon, AWS Graviton, Raspberry Pi) now gets a native image instead of requiring emulation. See [#1761](https://github.com/nextstrain/nextclade/issues/1761), [#1762](https://github.com/nextstrain/nextclade/pull/1762).

### Docker: multiple base image versions

Docker images are now published for multiple base image versions: 6 Alpine releases and 3 Debian releases, covering approximately 3 and 5 years respectively. Users can pin to a specific base version using tags like `:alpine3.18` or `:debian11`. Unversioned tags (`:alpine`, `:debian`) point to the latest base version. See the full list of available tags and platforms on [Docker Hub](https://hub.docker.com/r/nextstrain/nextclade/tags).

### Docker: breaking changes

- Default Debian base image changed from Debian 11 (Bullseye) to Debian 13 (Trixie). Users depending on Debian 11 can pin to `:debian11`.
- Scratch image: binary moved from `/nextclade` to `/usr/bin/nextclade`. Using `nextclade` without a path still works. Users referencing the absolute path `/nextclade` should update to `/usr/bin/nextclade`.

## 3.20.0

### Nextclade Web: show genome coverage outline behind "too many markers" message

When viewing dense regions with many mutations, the sequence view shows a "too many markers" message. The genome coverage outline is now visible behind this message, providing context about sequence coverage even when individual markers cannot be displayed. See [#1759](https://github.com/nextstrain/nextclade/issues/1759), [#1760](https://github.com/nextstrain/nextclade/pull/1760) for details.

### Nextclade schemas: typed dataset attributes field

Dataset attributes (`attributes` field in `pathogen.json` and dataset index) have been refactored from free-form key-value pairs to typed structs with explicit fields. The new structure provides better validation and documentation for dataset metadata fields like `name`, `reference name`, `reference accession`, and `clade`. The previous free-form `attributes` map is no longer supported.

### Nextclade schemas: cleanup

Several deprecated and unused fields have been removed from the dataset schema:

- Removed `enabled` field from datasets (was unused)
- Removed `official` field from datasets (community datasets are now detected by path prefix)
- Removed deprecated and experimental fields from `VirusProperties`: `compatibility`, `shortcuts`, `files`, `defaultCds`, `cdsOrderPreference`

These changes simplify the schema and remove legacy fields that were no longer used. Dataset authors should remove these fields from their `pathogen.json` files.

### Nextclade schemas: documentation improvements

Added doc comments and examples to JSON schema types, improving auto-completion and inline documentation in editors that support JSON Schema. Types with new documentation include:

- Dataset index types (`DatasetIndexJson`, `DatasetCollection`, `Dataset`, `DatasetVersion`)
- Output types (`NextcladeOutputs`, `ResultsJson`, `NextcladeErrorOutputs`)
- QC config and result types
- Tree and Auspice extension types
- Gene and annotation types
- Mutation and alignment types
- Pathogen config and phenotype types
- Alignment parameter types

### Nextclade documentation

- Fixed `ref_nodes` field types and added missing `qry[].name` field
- Added missing fields to pathogen config documentation
- Marked `clade_node_attrs.displayName` as required per schema
- Corrected `searchAlgo` enum value from `ancestor-latest` to `ancestor-nearest`
- Documented `aaMutLabelMap` (previously a TODO placeholder)
- Fixed QC examples to use `cdsName` instead of `geneName`

## 3.19.0

### Update Auspice tree visualization to 2.67.0

Auspice tree visualization package has been updated from 2.59.1 to 2.67.0. See Auspice changelog [here](https://github.com/nextstrain/auspice/releases).

### Nextclade Web: fix tree page stuck at loading screen

The tree visualization page could get stuck showing a loading spinner indefinitely after analysis completed. This has been fixed. See [#1721](https://github.com/nextstrain/nextclade/pull/1721) for details.

### Nextclade Web: fix duplicate sequence warnings

The results table could show false "duplicate sequence" warnings during and after analysis due to duplicate-name tracking data being appended repeatedly on each incremental result update. Additionally, stale tracking data from a previous analysis run was not cleared when starting a new run. See [#1734](https://github.com/nextstrain/nextclade/pull/1734), [#1744](https://github.com/nextstrain/nextclade/pull/1744) for details.

### Nextclade Web: fix auto-scroll hiding dataset search results

In the dataset selector, typing a search term caused the list to auto-scroll to the previously highlighted dataset, pushing filtered search results out of view. Auto-scroll now only triggers when the user explicitly selects a different dataset and no search term is active. See [#1746](https://github.com/nextstrain/nextclade/issues/1746), [#1747](https://github.com/nextstrain/nextclade/pull/1747) for details.

### Nextclade Web: handle undefined dataset gracefully

When a stale or invalid dataset was stored in the browser's local storage, navigating to the results, tree, or export pages could crash with an "Internal Error: Dataset not found" message. These pages now show a recovery UI with a link to return to the start page. The tree navigation link is also disabled until analysis has run. See [#1745](https://github.com/nextstrain/nextclade/issues/1745), [#1748](https://github.com/nextstrain/nextclade/pull/1748) for details.

### Nextclade Web: show actual WASM panic messages

When the Rust code running inside WebAssembly encounters an internal error (panic), Nextclade Web now displays the actual error message with file location instead of the generic "null pointer passed to rust" message. The "copy error" button formats the error in a code block for direct pasting into GitHub issues. See [#1749](https://github.com/nextstrain/nextclade/issues/1749), [#1750](https://github.com/nextstrain/nextclade/pull/1750) for details.

### Nextclade Web: fix missing row index on error and pending rows

Error and pending rows in the results table were missing the row index column, causing them to appear visually misaligned with successful result rows. See [#1751](https://github.com/nextstrain/nextclade/pull/1751) for details.

### Nextclade Web: document Chrome Private Network Access restrictions

Starting with v141, Chromium-based browsers (Chrome, Edge, Brave, Opera) block requests from HTTPS origins (like `https://clades.nextstrain.org`) to localhost URLs due to [Local Network Access](https://developer.chrome.com/blog/local-network-access) security restrictions. This affects loading local files via URL parameters (e.g., `?dataset-server=http://localhost:3001`). The documentation now explains the restriction and provides workarounds. See [#1753](https://github.com/nextstrain/nextclade/pull/1753) for details.

### Fix integer overflow in alignment band area calculation

Fixed an integer overflow in the alignment band area calculation that could occur on 32-bit platforms (including WebAssembly in browsers) when aligning very long or highly divergent sequences. The band area now uses 64-bit integers, and additional overflow checks have been added to band dimension calculations. See [#1749](https://github.com/nextstrain/nextclade/issues/1749) for details.

### Improve error message when alignment band area is exceeded

When the alignment band area limit is exceeded, Nextclade now displays a more informative error message. Large numbers are formatted for readability (e.g., "3.7B" instead of "3704350009"), and the message differentiates between likely causes based on the query-to-reference length ratio: concatenated sequences or assembly scaffolds when the query is much longer than the reference, or structural rearrangements or wrong reference when lengths are similar. See [#1752](https://github.com/nextstrain/nextclade/pull/1752) for details.

### Nextclade CLI: automatic retry for network requests

Nextclade CLI now automatically retries transient network failures when downloading datasets. This improves reliability on flaky connections. Retryable conditions include network errors, 5xx server errors, 429 rate limiting, and 408 timeouts. The retry budget is scoped per host with a maximum of 3 retries per request. See [#1723](https://github.com/nextstrain/nextclade/pull/1723) for details.

### Nextclade CLI: Mozilla CA certificates fallback for minimal containers

Nextclade CLI now bundles Mozilla's root CA certificates as a fallback for environments where system certificates are not installed (e.g., minimal Docker containers like `debian:stable` or `ubuntu:22.04` without the `ca-certificates` package). Previously, Nextclade CLI would fail with a "No CA certificates were loaded from the system" error in such environments. System certificates and user-provided certificates via `--extra-ca-certs` are still loaded when available and combined with the bundled Mozilla roots. See [#726](https://github.com/nextstrain/nextclade/issues/726), [#1723](https://github.com/nextstrain/nextclade/pull/1723) for details.

### Nextclade CLI: zstd compression for HTTP transfers

Nextclade CLI now accepts zstd content encoding for HTTP responses when downloading datasets. Zstd was already supported for file decompression; this extends it to the HTTP transfer layer, where it joins gzip, brotli, and deflate. See [#1723](https://github.com/nextstrain/nextclade/pull/1723) for details.

### Major dependency upgrades

Nextclade has been upgraded to Rust 2024 edition, along with updates to the Rust and WebAssembly toolchains, Node.js, React, Next.js, and many other dependencies. See [#1716](https://github.com/nextstrain/nextclade/pull/1716), [#1719](https://github.com/nextstrain/nextclade/pull/1719) for details.

## 3.18.1

### Fix: allow `--output-annotation-gff` and `--output-annotation-tbl` as sole output arguments

Nextclade CLI now correctly allows `--output-annotation-gff` and `--output-annotation-tbl` to be used as standalone output arguments without requiring other output files like `--output-tsv` or `--output-all`. Previously, using only these annotation output arguments would incorrectly trigger an error requiring at least one other output file argument to be specified. See [#1707](https://github.com/nextstrain/nextclade/issues/1707) for details. Thanks @ammaraziz for bug report.

## 3.18.0

### Dataset version selector

Nextclade Web now includes a dataset version (tag) selector in single-dataset mode. This allows you to select a specific version of a dataset instead of always using the latest version. This is useful when you want to reproduce results using an older dataset version or when testing unreleased dataset updates.

### Dataset collection badges

Dataset collection names are now displayed as colored badges in the dataset info section in Nextclade Web. These badges show which collection each dataset belongs to (e.g., "nextstrain" or "community" collections) and include optional icons for better visual distinction.

### Customizable "Relative to" dropdown

Dataset authors can now customize the display names and descriptions for built-in entries in the "Relative to" dropdown (reference, parent, and clade founder nodes) in Nextclade Web. This allows datasets to provide more context-specific terminology for phylogenetic comparison targets. See [#1683](https://github.com/nextstrain/nextclade/issues/1683) for details.

### Fix "Reset" button behavior

The "Reset" button in the "Select dataset" section on the main page of Nextclade Web now correctly clears the currently selected dataset(s) in both single-dataset and multi-dataset modes.

### Fix dataset loading and persistence issues

Numerous fixes have been made to improve dataset loading and persistence in Nextclade Web:

- Fixed dataset persistence after page reload
- Fixed loading single datasets from localhost servers using `?dataset-url` parameter
- Fixed handling of `?dataset-server` URL parameter during initialization
- Fixed handling of `?dataset-tag` URL parameter: non-latest tags no longer cause "dataset not found" errors
- Fixed automatic updating of datasets when using the latest tag: Nextclade now picks up new versions automatically unless you explicitly select an older version
- Improved detection of non-default dataset servers to ensure correct dataset persistence behavior

### Fix "updated at" date-time formatting

Fixed "updated at" date-time formatting in Nextclade Web to display seconds consistently across all dataset tags

### Improve error messages when invalid dataset tags are specified

When an invalid dataset tag is provided via `?dataset-tag` URL parameter or selected in the dataset version dropdown, Nextclade Web now displays a clearer error message indicating that the specified tag was not found.

### Fix dataset clearing when switching dataset servers

Dataset selection is now properly cleared when switching to a non-default dataset server

### JSON schema additions

Added JSON schema definitions for Auspice Nextclade extensions (`.meta.extensions.nextclade`), enabling better validation and tooling support for dataset authors.

## 3.17.0

### Add trailing semicolon to Newick format output

Newick format output now includes a trailing semicolon for better compatibility with parsers.

### Remove extra quotation marks around filepaths

Nextclade would erroneously add double quotation marks when printing paths. This has been fixed.

### Add more JSON schema definitions

We have added JSON schema definitions for `Dataset` and `DatasetCollection` types, both are parts of the `DatasetIndexJson`. You can find the latest definitions and documentation [here](https://github.com/nextstrain/nextclade/tree/release/packages/nextclade-schemas)

### Add `$schema` field to JSON outputs

We have added an optional `$schema` field to JSON input and output files. This is a convention used to indicate which JSON schema definition the output conforms to. This can be useful for validation and for tooling that supports JSON schema (e.g. autocomplete and documentation in VSCode when editing `pathogen.json` file).

## 3.16.0

### Introduce JSON Schema definitions

We now provide [JSON Schema](https://json-schema.org/) definitions for some of the JSON-based Nextclade file formats. You can find the latest definitions and documentation [here](https://github.com/nextstrain/nextclade/tree/release/packages/nextclade-schemas). You can also generate schemas for your current version of Nextclade CLI using the newly added `nextclade schema write` command.

These schemas enable validation and parser code generation (among other things) to help in development and maintenance of projects using JSON-based Nextclade formats. We would like to emphasize that currently all JSON-based Nextclade formats are unstable and can change even in minor and patch releases. Addition of schemas don't change these stability guarantees, but could help in reducing and fixing breakage after breaking changes.

### Implement amino acid mutation labels

We added functionality to detect labeled amino acid mutations if dataset authors choose to define labels for them. This is similar to the existing labeled nucleotide mutations functionality, but for amino acid sequences. This could be useful to mark particular mutations of interest. Once datasets start adopting this functionality (by adding configuration to the `mutLabels.aaMutLabelMap` in `pathogen.json` of a dataset), you can find the results in the `privateAaMutations.labeledSubstitutions` column/field of Nextclade output files.

## 3.15.3

### fix: ensure GFF3 fields are correctly percent-encoded and decoded

[GFF3 specification](https://github.com/The-Sequence-Ontology/Specifications/blob/fe73505276dd324bf6a55773f3413fe2bed47af4/gff3.md#description-of-the-format) requires certain characters in values and in attributes to be encoded using percent-encoding. Nextclade previously did not comply with this requirement, which could lead to incorrectly formatted annotation-related outputs (such as `annotation` field in JSON output or values in GFF3 output annotation). This has been fixed.

## 3.15.2

### fix: calculate phenotypes even if there's no tree

Nextclade now calculates and displays phenotype data even for datasets which have no reference tree. The clade ignoring feature does not apply for such datasets (because no clade assignment is possible without a tree).

### fix: collapse -0.0 to 0.0 in phenotype values

Nextclade will no longer display or output negative zeroes in phenotype data.

### fix: ensure CSV column and category selection is additive

Nextclade now correctly adds all entries together, when mixing individual columns and column categories in CSV and TSV output columns selection configuration (e.g. in `--output-columns-selection` CLI argument). Previously one would incorrectly overwrite the other.

### fix: ensure canonical order of CSV columns

Order of columns in CSV and TSV is now always enforced to be the same, regardless of presence or absence of certain columns.

## 3.15.1

### Nextclade Web: fix empty results table

Results table could sometimes be empty when starting Nextclade analysis from URL paramteres. This have been fixed.

## 3.15.0

### Nextclade Web: fix country colorings in output tree json [#1646](https://github.com/nextstrain/nextclade/pull/1646)

Colors for "country", "region" and "division" are now correctly displayed in tree view

### CDS coverage [#1514](https://github.com/nextstrain/nextclade/pull/1514)

Nextclade now calculates amino acid coverage of each CDS. You can find this information:

- in output files: in the column or field `cdsCoverage`
- in Nextclade Web: in the tooltip of the "Cov." column on "Results" page

## 3.14.5

### Nextclade Web: disable "Relative to" dropdown when dataset has no reference tree

When using a dataset without reference tree for analysis, the "Relative to" dropdown has no meaning - the target for comparisons is always reference sequence node, because there is no information about any other nodes. We now disable this dropdown for datasets without trees.

## 3.14.4

### Fix seed coverage calculation for short references

During alignment, seed coverage is now computed as the total seed length divided by the shorter of the query or reference. This ensures correct behavior when references are shorter than queries, without requiring artificially low `min_seed_cover` values.

### Nextclade Web: fix crash when using `?multi-dataset` URL parameter

When used `?multi-dataset` URL parameter, Nextclade Web could crash under certain conditions. This has been fixed.

### Nextclade Web: workaround double run

When using URL parameters, Nextclade could sometimes spawn multiple copies of the analysis run. This could result in duplicated sequences being reported in the results table erroneously as well as in other unwanted effects. We added a workaround to mitigate this problem. Please report bugs by submitting a [GitHub issue](https://github.com/nextstrain/nextclade/issues).

## 3.14.3

### Fix dataset suggestions and sorting for short references

Update minimizer-based scoring to better handle cases where the reference sequence is much shorter than the query sequence. The previous approach assumed full-genome references and could underestimate scores for partial references such as single genes. The revised method adjusts the normalization to avoid penalizing such cases, improving robustness without requiring changes to the index format. This resolves issues observed in datasets like yellow fever.

This improves dataset suggestions in Nextclade Web and dataset detection in `nextclade sort` CLI command. This also changes the scale of values of column `score` in the TSV output of `nextclade sort` command.

## 3.14.2

### Nextclade Web: crash with custom Auspice JSON dataset

When an Auspice JSON dataset is provided as whole-dataset input through `?dataset-json-url`, Nextclade Web could crash under certain conditions. This has been fixed.

## 3.14.1

### Nextclade Web: crash with custom datasets

When a custom dataset is provided through `?dataset-url`, Nextclade Web could crash under certain conditions. This has been fixed.

## 3.14.0

### Nextclade Web: multi-dataset mode

Nextclade Web now allows to run analysis for multiple datasets at once.

You could provide sequences belonging to multiple organisms or for the dame organism, but based on different reference sequences. On "Multiple datasets" tab, Nextclade will try to deduce datasets that are best matching your sequences. You can then proceed to running analysis for each dataset. If multiple datasets have been detected, you will see a "Dataset" dropdown on "Results", "Tree" and "Export" page, which allows you to switch between results for different datasets.

In multi-dataset mode, the "Export" page now also contains an "Export all to Excel" button, which allows to download .xlsx file containing all analysis results in tabular format, one dataset per sheet. This is the same data as in CSV/TSV files, but aggregated into a single file.

When starting Nextclade analysis using URL parameters, you can add `?multi-dataset` to run in multi-dataset mode.

Nextclade is now using new global search algorithm to find the suggested datasets for your sequences. It tries to minimize the number of datasets, while optimizing their relevance.

This is a convenience feature, i.e. the analysis runs for each dataset are still independent, just like in single-dataset mode, except you don't need to run multiple analyses for each dataset manually now.

This could be useful if you analyze one or multiple a FASTA files containing a mixture of sequences obtained from different organisms, strains or genome segments.

### Nextclade Web: add "Download SVG" button to "Tree" page

Top-right corner of the "Tree" page, there is now a "Download SVG" button. It allows to download the tree visualization and other contents of the page, including applied filters and zoom, to an SVG file. This functionality is similar to that is offered by Auspice.

### Nextclade Web: add "Focus on selected" toggle on "Tree" page

Adds a sidebar toggle on "Tree" page that emphasizes visible nodes by expanding them to occupy more vertical space, improving focus on filtered or zoomed subsets. Designed to enhance visibility in large phylogenetic trees. This is an Auspice feature which was introduced in [Auspice 2.59.0](https://github.com/nextstrain/auspice/releases/tag/v2.59.0) and now also available in Nextclade.

### Nextclade CLI: global dataset search mode for `sort` command

You can now add `--global` to `sort` command to enable global search algorithm to find the minimal set of suggested datasets for your sequences. Note that this mode disables streaming of results, because the optimization step requires knowing datasets for all sequences in advance. This may lead to increased memory consumption for large inputs.

This is an experimental feature. Use with caution.

### Nextclade CLI: fix panics

Some of the expected errors (e.g. invalid input files) in Nextclade CLI would previously cause panics (crashes). Now these errors are handled more gracefully and the visual output of these errors to the console is now cleaner and more concise.

### Nextclade CLI: fix console color mode handling

Nextclade CLI previously output colored messages (with ANSI sequences) even if output is not a TTY (e.g. redirected to a file). This has now been fixed.

For additional configuration, the CLI arguments have been added, as well as proper handling of environment variables typically used to control console coloring.

The following priority rules apply:

- Nextclade detects output target (TTY or not) and outputs appropriately for the target by default

- If any of the environment variables: `COLOR` (`auto|always|never`), `NO_COLOR` (set), `CLICOLOR_FORCE=1` are found, then they override the default

- If arguments `--color=auto|always|never` or `--no-color` (shortcut for `--color=never`) are found, they override the defaults and environment variables. If multiple `--color` or `--no-color` arguments present, then only the argument that comes last is taken into account.

Known issue: `--help` coloring is not affected by `--color` and `--no-color` arguments: [#1629](https://github.com/nextstrain/nextclade/issues/1629))

## 3.13.3

### Fix crash when exporting annotations for sequences with missing genes

Nextclade Web and CLI would crash when attempting to output GFF and TBL files where entire genes are unsequenced or otherwise missing. This has been fixed.

## 3.13.2

### Speed up Nextclade web, fix crash when using files >45MB on Chromium v136 browsers

In recently released version 136, Chromium-based browsers (e.g. Chrome, Edge) [reduced the maximum allowed fixed array size], causing Nextclade web to crash when files bigger than 46,505,915 bytes are used.

It turns out that avoiding the need for a large array gets rid of most of the delay between clicking "Run" and the start of the analysis. For files of ~60MB the time saved is on the order of 5 seconds. A small but noticeable performance win! See [issue #1605] and [PR #1606] for more details.

[reduced the maximum allowed fixed array size]: https://issues.chromium.org/issues/415572399
[issue #1605]: https://github.com/nextstrain/nextclade/issues/1605
[PR #1606]: https://github.com/nextstrain/nextclade/pull/1606

## 3.13.1

### Fix crash on empty query annotations

For certain samples which end up with an empty output genome annotation Nextclade Web could crash. This is now resolved.
See [#1601](https://github.com/nextstrain/nextclade/issues/1601),[#1602](https://github.com/nextstrain/nextclade/issues/1602). Thanks @theosanderson for reporting.

## 3.13.0

### Output genome annotations

Nextclade now outputs genome annotations for each unaligned input sequence.

These annotations are derived from reference annotation (coming from a dataset or from `--input-annotation`), but with the ranges of genetic features (genes, CDSes) adjusted for unaligned input sequences. The word "unaligned" here refers to the input sequences being analyzed and before they are aligned, i.e. as they come in the input fasta file(s).

These annotations can serve as a starting point for submissions to genetic databases. They also allow to extract nucleotide sequences of genes and CDSes from unaligned sequences, if you need this. Note that the extraction from aligned sequences (as being output by Nextclade) can still be done using reference annotation.

Nextclade supports 2 formats for output annotations:

- Genbank's 5-column tab-delimited feature table (TBL) format ([spec](https://www.ncbi.nlm.nih.gov/genbank/feature_table/))

- Generic Feature Format Version 3 (GFF3) ([spec](https://github.com/The-Sequence-Ontology/Specifications/blob/master/gff3.md))

Both formats contain the same information, but GFF3 contains slightly more metadata due to this format being more flexible. Use one or the other, depending on your needs.

In Nextclade Web, these new output annotations can be downloaded on the "Export" page, in the `nextclade.tbl
` and `nextclade.gff` sections.

In Nextclade CLI, if you are using `--output-all` the annotations are emitted into output directory as files `nextclade.tbl` and `nextclade.gff`. You can also add `--output-annotation-tbl` and/or `--output-annotation-gff` to override the path, or you can use only these parameters and omit `--output-all`, to emit only specified individual files (similar to all other `--output-*` parameters).

Please note that the annotations can only be output if there's a reference annotation on the input (from a dataset or from `--input-annotation`).

This feature is still in an experimental phase. Please report bugs by submitting a [GitHub issue](https://github.com/nextstrain/nextclade/issues).

## 3.12.0

### Forbid reference sequences with gaps

Starting from this version, Nextclade won't accept reference sequences (`reference.fasta`) which contain gap characters (`-`).

This is true for reference sequences in Nextclade datasets (provided as `--input-dataset`, `--dataset-name` in CLI, or `?input-dataset`, `?dataset-name` in web), Auspice JSON datasets (through `--input-dataset-json` or `?input-dataset-json`) as well as for individually provided reference sequences, in absence of a dataset or when overriding its files (`--input-ref`, `?input-ref`).

We could not find meaning for the gaps in reference sequences in the context of Nextclade (pairwise alignment and comparison of sequences to a reference). When a reference with gaps have been used, it could have been causing errors and even possibly produced incorrect results silently.

Starting from this version, Nextclade will now stop with an explicit error if it detects gaps in reference sequence. To resolve, please use a reference sequence without gaps, if possible, or notify dataset authors about the problem.

If you think that Nextclade needs to support reference sequences with gaps, please submit a new issue and explain your use-case and motivation on GitHub: https://github.com/nextstrain/nextclade/issues

## 3.11.0

### Alignment presets

Nextclade CLI now supports `--alignment-preset` argument, which switches between pre-defined sets of alignment parameters. Currently available values are:

- `default`: Suitable for aligning very similar sequences (this is the default)
- `high-diversity`: Suitable for more diverse viruses
- `short-sequences`: Suitable for short and partial sequences

This is an experimental feature. Presets are subject to change.

### Fix crash with empty reference sequence

Nextclade crashed when an empty reference sequence file is provided. Now Nextclade checks for this condition and reports a useful error message instead.

## 3.10.2

### Correctly handle comments in GFF3 files

Nextclade sometimes reported an error in GFF3 files containing comments. This has been fixed now.

### [cli] Fix verbosity CLI arguments

The Nextclade CLI arguments `-v` and `-q` were having no effect after a recent update. This has been fixed now.

## 3.10.1

### [web] Fetch custom inputs from URLs using correct "Accept" HTTP header

Fixes Nextclade Web adding header `Accept: application/json, text/plain, */*` when making `GET` HTTP requests when fetching input files from use-provided URLs. This caused problems when fetching files from sources which allow to choose between different file formats using `Accept` header. The response would come in JSON format and this is not what we want. Now we add `Accept: text/plain, */*`, preferentially fetching all inputs as plaintext, as intended.

## Nextclade 3.10.0

### [web] Add links to open reference trees in nextstrain.org

You can now click on "Open tree" link in the dataset info box to open reference tree of this dataset on [nextstrain.org](https://nextstrain.org/). This allows to browse the current trees for each dataset without running Nextclade analysis. If a dataset does not provide a reference tree, the link will be disabled.

### [web] Correctly disable "Load example" links

The "Load example" links are now correctly disabled, not hidden, for the datasets which do not provide example sequence data.

## Nextclade 3.9.1

### Fix: clade mismatch between placed node and parent node

This version addresses an issue when sometimes clade (or clade-like attribute, such as lineage) of the placed query node might not always match the clade of its parent.

The query node placement is adjusted during the [greedy tree building](https://docs.nextstrain.org/projects/nextclade/en/stable/user/algorithm/03-phylogenetic-placement.html#tree-building), and sometimes the branch needs to be split and a new auxiliary internal node to be inserted to accommodate the new node. Previously, Nextclade would copy the clade of this internal node from the attachment target node. However, this is not always correct and can lead to mismatch between clade of the query node and of the new internal node.

In this version we added a voting mechanism, which calculates a [mode](<https://en.wikipedia.org/wiki/Mode_(statistics)>) of the clades involved: of the parent, target and query nodes. The same procedure is repeated for each clade-like attribute. After that, in some cases, branch labels also need to adjust their positions.

This should not change the clade assignment for query samples, but only the clades of the inserted auxiliary internal nodes, to make sure that the tree is consistent.

## Nextclade 3.9.0

### Nextclade CLI: Obtain CA certificates from platform trust store; add `NEXTCLADE_EXTRA_CA_CERTS` / `--extra-ca-certs`

Nextclade CLI users have previously reported issues with CA certificates when fetching datasets from an organization's network (e.g. in a university or in a company).

Starting with this version, Nextclade CLI respects the OS-level trust store configurations. This includes private CAs and self-signed certificates. Ensures backward compatibility and functionality across different platforms, including those lacking a native trust store or with outdated ones.

We introduced a `NEXTCLADE_EXTRA_CA_CERTS` environment variable and `--extra-ca-certs` option which allow adding additional CA certificates to the trust store specifically for Nextclade, for when modifying the system's trust store isn't desirable/possible. See [#1536](https://github.com/nextstrain/nextclade/pull/1536) for more details.

### Update Auspice tree visualization to 2.58.0

Auspice tree visualization package has been updated from 2.56.0 to 2.58.0. See Auspice changelog [here](https://github.com/nextstrain/auspice/releases).

## Nextclade 3.8.2

### Fix detection of number of threads Nextclade Web

Sometimes Nextclade Web would detect incorrect number of available CPU threads and would create too many processing threads for processing. This could cause additional overhead and slowdown the runs. We observed this behavior on non_chromium based browsers, such as Firefox and Safari. This has been fixed now. The number of threads has been clamped to 3 by default. You can modify this in "Settings" dialog.

## Nextclade 3.8.1

### Fix crash when using column config in Nextclade Web

Since 3.8.0 Nextclade could crash when particular combinations of CSV/TSV columns selected in "Column config" tab on "Export" page in Nextclade Web or with `--output-columns-selection` argument in Nextclade CLI. This has been resolved.

### Remove extra spaces in ref node selector

Remove extra spaces in the text of entries in the "Relative to" dropdown selector in Nextclade Web.

## Nextclade 3.8.0

### Relative mutations

Nextclade now calls mutations relative to multiple targets. Additionally, to previously available mutations relative to reference and mutations relative to parent tree node (private mutations), Nextclade now calls mutations relative to clade founder tree nodes, and relative to custom nodes of interest if defined in the dataset (e.g. vaccine strains).

Nextclade Web now has an additional dropdown selector for the target of mutation calling. Output files has new columns/fields for mutations relative to clade founders (`founderMuts`) as well as for mutations relative to custom nodes (`relativeMutations`).

See [documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/user/algorithm/05-mutation-calling.html) for more details.

### Update Auspice tree visualization to 2.56.0

Auspice tree visualization package has been updated from 2.55.0 to 2.56.0. See Auspice changelog [here](https://github.com/nextstrain/auspice/releases).

## Nextclade 3.7.4

### Nextclade Web

### Upgrade Auspice to 2.55.0, add polyfills

This definitively resolves crash due to missing JavaScript polyfills, which occurred in Nextclade Web 3.7.2

## Nextclade 3.7.3

### Nextclade Web

### Fix crash on tree page in Nextclade Web

Temporarily downgrade Auspice from 2.55.0 to 2.54.3 to prevent the tree page in Nextclade Web from crashing. The definitive fix will follow.

## Nextclade 3.7.2

### General

### [fix] Avoid duplicate node names in the output Auspice JSON tree

When multiple query samples were to be placed onto the same node on the reference tree, sometimes multiple auxiliary nodes could be created having the same name. Node names are expected to be unique for Auspice visualization to work correctly, so when visualizing the tree Auspice have been renaming these nodes and emitting warnings into browsers' dev console.

In this version we pick unique names for the auxiliary nodes during placement, so that there are no more warnings. Users may observe changes in some of the node names when inspecting output Auspice JSON file. However, this unlikely to affect most users' work.

### Nextclade Web

### [fix] Ensure dataset "updated at" date is displayed in Nextclade Web

Since 3.7.0 Nextclade Web is not showing "updated at" date for any datasets. This has been fixed.

### [fix] Ensure frame shift and insertion markers in sequence views can also be toggled

Most markers can be toggled on or off on the sequence views in "Settings" page in Nextclade Web, however frame shifts and insertions could not be. We added the missing toggles.

### [fix] Correctly style details/summary component

The text in details/summary ("collapse", "spoiler") component (e.g. the list of SC2 lineages) overflowing and producing garbled text in dataset readmes and changelogs. This has been fixed.

### [dep] Update Auspice tree visualization to 2.55.0

Auspice tree visualization package has been updated from 2.53.0 to 2.55.0. See Auspice changelog [here](https://github.com/nextstrain/auspice/releases).

### Internal

### [infra] Fix feature-policy and permission-policy HTTP headers

The deprecated `feature-policy` header was removed entirely and `interest-cohort` entry was removed from the `permission-policy` header. Latest versions of web browsers should no longer emit warnings into console.

### [test] Test Nextclade CLI on more Linx distros

Additionally to the previous, we now test Nextclade CLI on the following newer Linux distributions:

- Amazon Linux 2.0.2024
- Debian 12
- Fedora 41
- Oracle Linux 8.9
- Ubuntu 24.04

## Nextclade 3.7.1

### Warn if reference sequence does not match root sequence of the tree

When both a standalone reference sequence and Auspice tree containing `.root.sequence.nuc` are present, Nextclade will check that these are the same sequence. If not, a warning is emitted to stderr for Nextclade CLI and to browser's dev console for Nextclade Web. This is mostly useful for dataset authors, for debugging.

### Fix error when selecting a CDS in genome annotation visualization in Nextclade Web

Nextclade sometimes displayed an error in the peptide view when switching CDS by clicking on annotation visualization. This has been fixed now.

## Nextclade 3.7.0

#### Use Auspice JSON as a full dataset (experimental)

Nextclade can now optionally use Auspice datasets (in Auspice v2 JSON format) not only as reference trees, but also as self-contained full Nextclade datasets. Nextclade will take pathogen info, genome annotation, reference sequence, and, of course, reference tree from Auspice JSON. No other files are needed. This allows to use almost any Auspice dataset (e.g. from [nextstrain.org](https://nextstrain.org)) as Nextclade dataset.

- In Nextclade CLI, `--input-dataset` argument now also accepts a path to Auspice JSON file (in addition to accepting the usual paths to a dataset directory and zip archive)

- Nextclade Web now has a new URL parameter `dataset-json-url`, which accepts a URL to Auspice JSON file or even to a dataset URL on nextstrain.org

This feature is currently in experimental stage. For details and discussion see PR [#1455](https://github.com/nextstrain/nextclade/pull/1455).

#### Make reference tree branch attributes optional

Nextclade now accepts Auspice JSONs without `.branch_attrs` on tree nodes.

#### Allow `index` and `seqName` in column selection

Previously, Nextclade treated output CSV/TSV columns index and seqName as mandatory and they were always present in the output files. In this release they are made configurable. One can:

- in CLI: add or omit `index` and `seqName` values when using `--output-columns-selection` argument
- in Web: tick or untick checkboxes for `index` and `seqName` in "Column config" tab of "Export" page

#### Add dataset capabilities

The table in the `nextclade dataset list` command now displays an additional column "capabilities", which lists dataset capabilities, i.e. whether dataset contains information allowing clade assignment, QC, etc. The same information is available in JSON format (unstable) if you pass `--json` flag.

## Nextclade 3.6.0

#### Make reference tree node attribute `clade_membership` optional

Previously Nextclade required clade information to be always present in the input reference tree in the form of the `.node_attrs.clade_membership` field on each tree node. However, for certain datasets we might not have or need clade information. Making such datasets required workarounds, such as adding an empty string to the `clade_membership` field.

In this version we make `clade_membership` field optional. This allows to make datasets without clades. This is useful when working with organisms for which clades don't make sense or for which the nomenclature is not sufficiently established. This is also useful for dataset authors, who can now bootstrap simple datasets without clades first and then add clades and other features gradually later.

With this change, if `clade_membership` is not present in the dataset's reference tree nodes, then

- Clade assignment will not run

- Any clade-related functionality will not work

- Output JSON/NDJSON result entries will not contain clade field

- Clade column in output CSV/TSV will be empty

- Clade column in Nextclade Web will be empty

This change does not affect any other parts of the application. Notably, clade-like attributes (from `.meta.extensions.nextclade.clade_node_attrs`), if present, are still assigned and being written to the output as before.

## Nextclade 3.5.0

### Algorithm

#### Detect loss of amino acid motifs correctly

Nextclade sometimes failed to detect a motif loss if that motif was the only one in its category. This is now fixed and users could observe changes in detected lost motifs. This affects datasets using `aaMotifs` property in their pathogen.json file, notably the flu datasets.

### Nextclade Web

#### Ensure currently selected dataset is reloaded when it changes remotely

When `dataset-url` URL parameter is provided Nextclade Web would not update the dataset's pathogen.json file when remote dataset changes without changing its version. This is now fixed. It only affected users providing custom datasets using `dataset-url` URL parameter.

### General

#### Upgrade Auspice

The Auspice tree rendering package has been updated from version 2.52.1 to version 2.53.0. See the list of changes [here](https://github.com/nextstrain/auspice/releases)

## Nextclade 3.4.0

### Nextclade Web

#### Remove redundant scrollbars in dataset names

In dataset selector, sometimes there were extra scrollbars displayed to the right of the dataset names. This has been fixed.

#### Select suggested dataset automatically when suggestion is triggered manually

When suggestion is triggered manually, using "Suggest" button on main page, Nextclade will automatically select the best dataset as the current dataset. Previously this could only be done by clearing the current dataset first and then clicking "Suggest". When suggestion algorithm is triggered automatically, the behavior is unchanged - the dataset will not be selected.

### Nextclade CLI

#### Don't read dataset's `tree.json` and `genome_annotation.gff3` unless they are declared

Nextclade CLI will no longer read `tree.json` and `genome_annotation.gff3` from the dataset, unless they are declared in the `pathogen.json`. These are optional files and we cannot assume their presence or filenames.

#### Warn user if input dataset contains extra files

Nextclade CLI will warn users when input datasets contains extra files which are not declared in the dataset's pathogen.json, or if there's extra declarations of files in the pathogen.json, but the files are not actually present in the dataset. This is mostly only useful to dataset authors for debugging issues in their datasets.

#### Add Bioconda Linux ARM build

We added one more build variant to Bioconda distribution channel - for Linux operating system on 64-bit ARM hardware architecture. It uses `nextclade-aarch64-unknown-linux-gnu` executable underneath. This can be useful if you prefer to manage Nextclade CLI installation on your Linux ARM machine or in a Docker ARM container with Conda package manager. However, because Nextclade CLI is a self-contained single-file executable, we still recommend [direct downloads from GitHub Releases](https://github.com/nextstrain/nextclade/releases) rather than Conda or other installation methods.

## Nextclade 3.3.1

### Fix crash when using `--verbosity` option

Nextclade was crashing with internal error when `--verbosity` option was present. This has been fixed.

### Restrict Safari browser support to >= 16.5

Nextclade reports WebWorker-related errors when analysis is started on Safari browser. The minimum working version of Safari we were able to successfully test Nextclade on is 16.5. We still recommend using Chrome or Firefox for the best experience.

## Nextclade 3.3.0

### General

#### Allow FASTA files with leading newlines

Previously Nextclade would report an error "Expected character '>' at record start" when input FASTA file contained trailing newline or when it was empty. This was fixed.

### Nextclade Web

#### Don't run dataset suggestion when navigating to "Datasets" page

Dataset suggestion will no longer run each time "Datasets" page is opened

#### Upgrade Auspice tree renderer from version 2.51.0 to 2.52.1

See changelog [here](https://github.com/nextstrain/auspice/blob/master/CHANGELOG.md)

## Nextclade 3.2.1

### Nextclade CLI

#### Fix "Dataset not found" error when using `nextclade dataset get` with `--tag` argument.

This fixes a bug in the dataset filtering logic causing "Dataset not found" error when even correct name and tag were requested using `nextclade dataset get` with `--tag` argument.

## Nextclade 3.2.0

### General

#### Minimizer search algorithm configuration has been improved

Minimizer search algorithm used in dataset auto-suggestion in Nextclade Web as well as in `sort` command of Nextclade CLI.

The default value for minimum match score (`--min-score`) has been reduced from 0.3 to 0.1. The default value for minimum number of hits (`--min-hits`) required for a detection has been reduced from 10 to 5. This should allow to better handle more diverse viruses.

If there is a sufficiently large gap between dataset scores, the algorithm will now only consider the group of datasets before the gap. The gap size can be configured using `--max-score-gap` argument in Nextclade CLI. The default value is `0.2`.

Additionally, in Nextclade CLI `sort` command the algorithm now chooses only the best matching dataset. In order to select all matching datasets, the `--all-matches` flag has been added.

### Nextclade CLI

#### Sequence index in the output TSV file of the `sort` command

The TSV output of the `sort` command (requested with `--output-results-tsv`) now contains additional column: `index`. The cells under this column contain index of the corresponding input sequence in the FASTA file. These indices can be used in the downstream processing to reliably map input sequences to the output results. Sequence names alone can be unreliable because they are arbitrary strings which are not guaranteed to be unique.

## Nextclade 3.1.0

### CLI

#### PCR primers are back in Nextclade CLI

Due to popular demand, we are bringing back `--input-pcr-primers` argument for Nextclade CLI, which accepts a path to `primers.csv` file. The feature works just like it did prior to release of Nextclade v3, except `primers.csv` is never read from a dataset - you always need to provide it separately. At the same time, we removed support for `primers` field from `pathogen.json`, because it was too difficult to make a correct JSON object and it would conflict with the primers provided with `--input-pcr-primers`.

### Web

#### Fix results table stripes

Results table stripes are always alternating now, regardless of sorting and filtering applied. This is only a visual change and does not affect any functionality.

## Nextclade 3.0.1

#### Bug fixes

- Fixed a bug introduced in v3.0.0 which caused the default path for translations to be incorrect. This affected only users who used `--output-all` without passing a custom path template via `--output-translations`. The new default path is `nextclade.cds_translation.{cds}.fasta` where `{cds}` gets replaced with the name of the CDS, e.g. `nextclade.cds_translation.S.fasta` for SARS-CoV-2's spike protein.

- Fixed a bug where `nextclade dataset get` command fails to download a dataset if a dataset has more than one version released.

#### Documentation

- Added a section to the v3 migration guide about the renamed default path for translations, a breaking change. The new default output path for translations is `nextclade.cds_translation.{cds}.fasta`. Before v3, the default path was `nextclade_gene_{gene}.translation.fasta`. You can emulate the old (default) behavior by passing `--output-translations="nextclade_gene_{cds}.translation.fasta"` to `nextclade3`.

### Fix links

Fixed links on navigation bar: "Docs" and "CLI"

## Nextclade 3.0.0

We are happy to present a major release of Nextclade, containing new features and bug fixes.

> ⚠️ This release contains breaking changes which may require your attention.

---

Useful links:

- [Nextclade Web v3](https://clades.nextstrain.org)
- [Nextclade Web v2](https://v2.clades.nextstrain.org) - if you need the old version, e.g. if you have custom v2 datasets
- [Nextclade CLI releases](https://github.com/nextstrain/nextclade/releases) - all versions
- [Nextclade user documentation](https://docs.nextstrain.org/projects/nextclade/en/stable/index.html) - for detailed instructions on how to use Nextclade Web and Nextclade CLI
- [Nextclade dataset curation guide](https://github.com/nextstrain/nextclade_data/blob/master/docs/dataset-curation-guide.md) - if you have a custom Nextclade dataset or want to create one
- [Nextclade source code repository](https://github.com/nextstrain/nextclade) - for contributors to Nextclade software (code, bug reports, feature requests etc.)
- [Nextclade data repository](https://github.com/nextstrain/nextclade_data) - for contributors to Nextclade datasets (add new datasets, update existing ones, report bugs, etc.)
- [Nextclade software issues](https://github.com/nextstrain/nextclade/issues) - to report bugs and ask questions about Nextclade software
- [Nextclade data issues](https://github.com/nextstrain/nextclade_data/issues) - to report bugs and ask questions about Nextclade datasets
- [Nextstrain discussion forum](https://discussion.nextstrain.org) - for general discussion and questions about Nextstrain

---

### BREAKING CHANGES

This section briefly lists breaking changes in Nextclade v3 compared to Nextclade v2. Please see [Nextclade v3 migration guide](https://docs.nextstrain.org/projects/nextclade/en/stable/user/migration-v3.html) ([alternative link](https://github.com/nextstrain/nextclade/blob/master/docs/user/migration-v3.md)) for a detailed description of each breaking change and of possible migration paths.

1. Nextalign CLI is removed, because Nextclade CLI can now do everything that Nextalign v2 did
2. Potentially different alignment and translation output due to changes in the seed alignment algorithm. Some of the alignment parameters are removed. Default parameters of new parameters might need to be adjusted.
3. Potentially different tree output due to a new tree builder algorithm.
4. Dataset file format and dataset names have changed.
5. Some CLI arguments for individual input files are removed.
6. Some output files are removed
7. Genome annotation CLI argument is renamed
8. URL parameters in Nextclade Web have changed
9. CDS instead of genes

The sections below list all changes - breaking and non-breaking. The breaking changes are denoted with word `[BREAKING]`.

If you encounter problems during migration, or breaking changes not mentioned in this document, please report it to the developers by [opening a new GitHub issue](https://github.com/nextstrain/nextclade/issues/new?title=[v3]).

---

### General changes

#### [BREAKING] Alignment

The seed matching algorithm was rewritten to be more robust and handle sequences with higher diversity. For example, RSV-A can now be aligned against RSV-B.

Parameters `minSeeds`, `seedLength`, `seedSpacing`, `minMatchRate`, `mismatchesAllowed`, `maxIndel` no longer have any effect and are removed.

New parameters `kmerLength`, `kmerDistance`, `minMatchLength`, `allowedMismatches`, `windowSize` are added.

Default values should work for sequences with a diversity of up to X%. For sequences with higher diversity, the parameters may need to be adjusted.

For short sequences, the threshold length to use full-matrix alignment is now determined based on `kmerLength` instead of the removed `seedLength`. The coefficient is adjusted to roughly match the old final value.

#### Genome annotation

##### Replace genes with CDSes

Nextclade now treats genes only as containers for CDSes ("CDS" is [coding sequence](https://en.wikipedia.org/wiki/Coding_region)). CDSes are the main unit of translation and a basis for AA mutations now. A gene can contain multiple CDSes, but they are handled independently.

##### Handle fragmentation of genetic features

A CDS can consist of multiple fragments. These fragments are extracted from the full nucleotide genome independently and joined together (in the order provided in the genome annotation) to form the nucleotide sequence of the CDS. The CDS is then translated and the resulting polypeptides are analyzed (mutations are detected etc.). This implementation allows to handle slippage (e.g. _ORF1ab_ in coronaviruses) and splicing (e.g. _tat_ and _rev_ in HIV-1).

##### Handle circular genomes

If genome annotation describes a CDS fragment as circular (wrapping around origin), Nextclade splits it into multiple linear (non-wrapping) fragments. The translation and analysis is then performed as if it was a linear genome.

Nextclade follows the [GFF3 specification](https://github.com/The-Sequence-Ontology/Specifications/blob/master/gff3.md#circular-genomes). Please refer to it for how to describe circular features.

##### Parse regions, genes and CDSes from GFF3 file

The GFF3 file parser has been augmented to support all the types of genetic features necessary for Nextclade to operate. There are still feature types which Nextclade ignores. We can consider supporting more types as scientific need arises.

#### Phylogenetic tree placement

Nextclade v3 now has the ability to phylogenetically resolve relationships between input sequences, where v2 would only attach each query sequence independently to the reference tree. Nextclade v3 thus may produce trees that are different from the trees produced in Nextclade v2.

Please read the [Phylogenetic placement](https://docs.nextstrain.org/projects/nextclade/en/stable/user/algorithm/05-phylogenetic-placement.html) section in the documentation for more details.

#### Don't count mutations to ambiguous nucleotides as reversions

We no longer treat mutations to ambiguous nucleotides as reversions, i.e. if the attachment node has a mutation mutated with respect to reference and the query sequence is ambiguous we previously counted this as a reversion. This change only affects "private mutation" QC score and the classification of private mutations into "reversion substitution" and "unlabeled substitution".

---

### Changes in Nextclade Web

#### Dataset autosuggestion

Nextclade Web can now optionally suggest the most appropriate dataset(s) for user-provided input sequences. Drop your sequences and click "Suggest" to try out this feature.

#### Genome annotation widget

Following changes in genome annotation handling, the genome annotations widget in Nextclade Web now shows CDS fragments instead of genes.

#### CDS selector widget in Nextclade Web

The gene selector dropdown in Nextclade Web's results table has been transformed into a more general genetic feature selector. It shows the hierarchy of genetic features if there are nested features. Otherwise, the list is flat, to save screen space. It shows types of each of the genetic feature (gene, CDS or protein) as colorful badges. The menu is searchable, which is useful for mpox and other large viruses with many genes. Only CDSes can be selected currently, but we may extend this in the future to more feature types.

#### Show ambiguous nucleotides in sequence views

Nucleotide sequence views (in the results table) now also show colored markers for ambiguous nucleotides (non-ACTGN).

#### Improve website navigation

The row of buttons, containing "Back", "Tree" and other buttons is removed. Instead, different sections of the web application are always accessible via the main navigation bar.

The "Export" ("Download") and "Settings" sections are moved to dedicated pages.

#### [BREAKING] Changed and removed some of the URL parameters

Due to changes in the dataset format and input files, the URL parameters have the following changes:

- `input-root-seq` renamed to `input-ref`
- `input-gene-map` renamed to `input-annotation`
- `input-pathogen-json` added
- `input-qc-config` removed
- `input-pcr-primers` removed
- `input-virus-properties` removed
- `dataset-reference` removed

#### [BREAKING] Removed some redundant output files

The `nextclade.errors.csv` and `nextclade.insertions.csv` files are removed and no longer appear in the "Export" dialog, nor are they included into the `nextclade.zip` archive of all outputs.

Errors and insertions are now included in the `nextclade.csv` and `nextclade.tsv` files.

#### Auspice updated from v2.45.2 to v2.51.0

The Auspice tree viewer component is updated from version 2.45.2 to 2.51.0. See the [Auspice releases](https://github.com/nextstrain/auspice/releases) or [changelog](https://github.com/nextstrain/auspice/compare/v2.45.2...v2.51.0#diff-06572a96a58dc510037d5efa622f9bec8519bc1beab13c9f251e97e657a9d4ed).

---

### Changes in Nextclade CLI

#### [BREAKING] Nextalign CLI is removed

Nextalign CLI is no longer provided as a standalone application along with Nextclade CLI v3 because Nextclade now has all the features that distinguished Nextalign. This means there's only one set of command line arguments to remember.
Nextclade CLI runs the same algorithms, accepts same the inputs and provides the same outputs as v2 Nextalign, plus some more. For most use-cases, the CLI interface and the input and output files should be the same or very similar.

#### [BREAKING] Some alignment parameters are removed

Due to changes in the seed alignment algorithm, the following parameters are no longer used and the corresponding CLI arguments and JSON fields under `alignmentParams` in `pathogen.json` (previously `virus_properties.json`) were removed:

```text
--seed-length
--seed-spacing
--max-indel
--min-match-rate
--min-seeds
--mismatches-allowed
```

The following new alignment parameters were added:

```text
--allowed-mismatches
--kmer-distance
--kmer-length
--min-match-length
--min-seed-cover
--max-alignment-attempts
--max-band-area
--window-size
```

#### [BREAKING] Some CLI arguments for individual input files are removed

Due to changes in the dataset format the following CLI arguments were removed:

```text
--input-virus-properties
--input-qc-config
--input-pcr-primers
```

in favor of `--input-pathogen-json`.

#### [BREAKING] Some CLI arguments for output files are removed

The arguments `--output-errors` and `--output-insertions` have been removed. Their information is now included in `--output-csv` and `--output-tsv`.

#### [BREAKING] Genome annotation CLI argument is renamed

The argument `--input-gene-map` renamed to `--input-annotation`. The short form `-m` remains unchanged.

#### [Breaking] Translation selection CLI argument is renamed

The argument `--genes` is renamed to `--cds-selection`. The short form `-g` remains unchanged.

#### Newick tree output

Nextclade can now also export the tree in Newick format via the `--output-tree-nwk` argument.

#### Optional input files

Most input files and files inside datasets are now optional. This simplifies dataset creation and maintenance and allows for step-by-step, incremental extension of them.
You can start only with a reference sequence, which will only allow for alignment and very basic mutation calling in Nextclade, and later you can add more functionality.
Optional input files also enable the removal of Nextalign CLI.

If you maintain a custom dataset or want to try creating one - refer to our [Dataset curation guide](https://github.com/nextstrain/nextclade_data/blob/master/docs/dataset-curation-guide.md). Community contributed datasets are welcome!

#### Added flag for disabling the new tree builder

The old phylogenetic tree placement behavior can be restored by adding the `--without-greedy-tree-builder` flag.

#### New arguments in `dataset list` command

The new argument `--only-names` allows to print a concise list of dataset names:

```bash
nextclade dataset list --only-names
```

The new argument `--search` allows to search datasets using substring match with dataset name, dataset friendly name, reference name or reference accession:

```bash
nextclade dataset list --search=flu
```

The argument `--json` allows to output a JSON object instead of the table. You can write it into a file and to postprocess it:

```bash
nextclade dataset list --json > "dataset_list.json"
nextclade dataset list --json | jq '.[] | select(.path | startswith("nextstrain/sars-cov-2")) | .attributes'
```

#### New subcommand: `sort`

The `sort` subcommand takes your sequences in FASTA format and outputs sequences grouped by dataset in the form of a directory tree. Each subdirectory corresponds to a dataset and contains an output FASTA file with only sequences that are detected to be similar to the reference sequence in this dataset.

Example usage:

```bash
nextclade sort --output-dir="out/sort/" --output-results-tsv="out/sort.tsv" "input.fasta"
```

This can be useful for splitting FASTA files containing sequences which belong to different pathogens, strains or segments, for example for separating flu HA and NA segments.

#### New subcommand: `read-annotation`

The `read-annotation` subcommand takes a GFF3 file and displays how features are arranged hierarchically as viewed by Nextclade. This is useful for Nextclade developers and dataset creators to verify (and debug) how Nextclade understand genetic features from a particular GFF3 file.

Example usage:

```bash
nextclade read-annotation genome_annotation.gff3
```

Type `nextclade read-annotation --help` for description of arguments.

---

### Performance improvements

#### Nextclade web now twice as fast when processing many sequences

Nextclade Web now uses multithreading more effectively. This results in faster processing of large fastas on computers with more than one processor. The speedup is around 2 for 1000 SARS-CoV-2 sequences on a multi-core machine.

---

### Internal changes

#### Ensure type safety across programming language boundaries

The new features caused changes in major internal data structures and made them more complex. We now generate JSON schema and Typescript typings from Rust code. This allows to find mismatches between parts written in different languages, and to avoid bugs related to data types.

#### Make positions and ranges in different coord spaces type-safe

The change in genome annotation handling had significant consequences for coordinate spaces Nextclade is using internally (e.g. alignment space vs reference space, nuc space vs aa space, global nuc space vs nuc space local to a CDS). In order to make coordinate transforms safer, we introduced new `Position` and `Range` types, different for each space. This prevents mixing up coordinates in different spaces.

---

## Older versions

For changes in older versions, see [docs/changes/CHANGELOG.old.md](https://github.com/nextstrain/nextclade/blob/master/docs/changes/CHANGELOG.old.md)
