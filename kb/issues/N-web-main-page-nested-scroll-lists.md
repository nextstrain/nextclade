# Main page lists of files and detected datasets scroll inside the scrolling page

## Problem

The list of added sequence files and the list of detected datasets on the main page each have `max-height: 320px` and `overflow: auto`, inside a page area that scrolls too. With many inputs the main page has three scroll areas on one screen.

Observed on clades.nextstrain.org (v3.30.0) with 16 files and 16 detected datasets:

- The file list shows 6 of 16 files at once (821 px of content in a 320 px box)
- The detected-dataset list shows about 2.5 of 16 datasets at once (2,116 px of content in a 320 px box), because each entry is about 130 px tall with reference, update date, dataset name, "Open tree" and "Load example"
- Each entry shows only "6%, 3 / 48": the list does not say which files or sequences a dataset matches, so the user cannot check the assignment before the run
- On a laptop screen (1366x657 page area) the "Run" button is below the first screen
- On touch screens a swipe that starts on a list scrolls that list first, by browser behavior; the page scrolls only from the margins or after the list reaches its end (not tested with touch input)

## Code

- File list: `Ul` in [packages/nextclade-web/src/components/Main/QuerySequenceList.tsx#L85-L89](../../packages/nextclade-web/src/components/Main/QuerySequenceList.tsx#L85-L89)
- Dataset list: `Ul` in [packages/nextclade-web/src/components/Main/DatasetMultiList.tsx#L22-L27](../../packages/nextclade-web/src/components/Main/DatasetMultiList.tsx#L22-L27)

## Fix direction

Let both lists flow in the page and show a summary with the details on demand: compact rows (dataset name, number of matched sequences, the files they come from) with the dataset details behind a disclosure, and a "Show all 16" control when the list is long. The design needs a decision.
