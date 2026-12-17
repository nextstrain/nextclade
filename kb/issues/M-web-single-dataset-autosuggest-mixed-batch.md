# Single-dataset mode auto-selects a dataset that fits only a small part of a mixed batch

## Problem

When the sequences of one run belong to several pathogens, automatic dataset suggestion in the "Single dataset" mode selects the top suggestion as the current dataset, even when that dataset matches only a small part of the sequences. The green "Run" button stays the primary action, and the only hint is a blue "Multiple matching datasets" notice below it, which reads as a choice between alternatives for the same sequences.

Observed on clades.nextstrain.org (v3.30.0) with 16 FASTA files of 16 pathogens, 3 sequences each (48 sequences): suggestion found 16 datasets, selected "Measles N450 (WHO-2012)" (3 of 48 sequences), and a press on "Run" ended with "Succeeded: 3. Failed: 45".

The notice does not tell apart the two situations that "several datasets match" covers:

- Alternatives: several datasets match the same sequences (for example a general and a lineage-specific dataset)
- Mixed batch: different sequences match different datasets, so no single dataset fits the batch, and only the "Multiple datasets" mode analyzes all of it

## Code

- Auto-selection of the first suggestion: `function SectionDatasetSingle()` ([packages/nextclade-web/src/components/Main/SectionDatasetSingle.tsx#L22-L29](../../packages/nextclade-web/src/components/Main/SectionDatasetSingle.tsx#L22-L29))
- First suggestion: `firstTopSuggestedDatasetAtom` ([packages/nextclade-web/src/state/autodetect.state.ts#L175-L180](../../packages/nextclade-web/src/state/autodetect.state.ts#L175-L180))
- Notice: `function SuggestionAlertMainPage()` ([packages/nextclade-web/src/components/Main/SuggestionAlertMainPage.tsx#L56-L69](../../packages/nextclade-web/src/components/Main/SuggestionAlertMainPage.tsx#L56-L69))

## Fix direction

Tell a mixed batch from alternatives with the per-sequence suggestion results: a batch is mixed when the union of the top datasets covers sequences that the first dataset does not. For a mixed batch, say so in the notice ("Your sequences match 16 different datasets. One dataset analyzes 3 of 48 sequences.") and offer the "Multiple datasets" mode as the primary action, so the user reaches a result for every sequence. The design of the notice and the primary action needs a decision.
