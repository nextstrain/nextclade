# The phase of a truncated CDS segment is wrong when the segment phase is 1 or 2

## Problem

When a query covers only part of a CDS segment, the per-query annotation shifts the segment phase by the number of truncated bases at the 5' end. `Phase::shifted_by` computes `Phase::from_begin(phase + amount)`, which treats the phase as a local begin. The phase after removing `amount` bases from the 5' end of a segment with phase `p` is `(p + 3 - amount % 3) % 3`. The two agree only for phase 0. Example: phase 1 shifted by 1 gives 1 instead of 0; phase 2 shifted by 0 gives 1 instead of 2.

Today every first segment has phase 0, so the defect reaches only later segments of a multi-segment CDS whose phase is 1 or 2 and whose 5' end lies outside the alignment. The wrong value goes to the `phase` column of the GFF3 export.

## Code

- [packages/nextclade/src/gene/phase.rs](../../packages/nextclade/src/gene/phase.rs), lines 38 to 42: `shifted_by`
- [packages/nextclade/src/run/nextclade_run_one.rs](../../packages/nextclade/src/run/nextclade_run_one.rs), lines 733 to 738: the callers in `calculate_truncation`

## Fix

- Compute the shifted phase as `(p + 3 - amount % 3) % 3`, and reduce `amount` modulo 3 before the addition

## Validation

- Unit test with rows for phases 0, 1 and 2 and shifts 0 to 3, including phase 1 shifted by 1 giving 0
