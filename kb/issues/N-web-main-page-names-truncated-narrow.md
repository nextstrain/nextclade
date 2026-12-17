# Main page cuts file and dataset names on narrow screens

## Problem

On tablet and phone widths the main page cuts the names of added files and detected datasets with an ellipsis. The cut removes the part that tells similar items apart: file names lose their date or batch suffix, and dataset names lose their lineage or segment.

Observed on clades.nextstrain.org (v3.30.0):

- 390x844 (phone): "sars-cov-2_wastewater_run-2026...", "influenza-A-H1N1pdm_HA_week...", "Measles N450...", "Mpox virus (Li..."; the file sizes are cut off too
- 768x1024 (tablet, two columns): "Measles N...", "Mpox viru...", "Enterovirus ..."

## Code

- File list rows: `Li` in [packages/nextclade-web/src/components/Main/QuerySequenceList.tsx](../../packages/nextclade-web/src/components/Main/QuerySequenceList.tsx)
- Dataset rows: `Li` in [packages/nextclade-web/src/components/Main/DatasetMultiList.tsx](../../packages/nextclade-web/src/components/Main/DatasetMultiList.tsx)

## Fix direction

Wrap names onto a second line instead of cutting them, or cut in the middle so the end of the name stays visible, and keep the file size on its own line on narrow screens.
