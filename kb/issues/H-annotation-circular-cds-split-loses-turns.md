# Circular CDS split loses whole turns and misplaces pieces

## Problem

A CDS row on a circular sequence whose end passes the end of the sequence is split into pieces at the origin. The split uses `segment_end % landmark_end`, which is wrong in three cases (probes with a CLI build, landmark with `Is_circular=true`):

- An end that is an exact multiple of the landmark end: landmark `1..99`, CDS `91..198` gives a last piece `0..0`; the CDS has 9 bases instead of 108, exit status 0. This is silent data loss
- A landmark that does not start at 1: landmark `11..100`, CDS `91..120` gives a second piece of 10 bases instead of 20
- An end more than one full period past the landmark end: landmark `1..100`, CDS `91..250` skips the middle turn

The pieces after the origin also copy the phase and frame of the whole row: for row `91..120` at period 100 the second piece has phase 0 instead of 2, and this value reaches the GFF3 and TBL outputs.

No dataset annotation in `nextclade_data` has `Is_circular`, so the defect affects user annotations only.

## Code

- `fn split_circular_cds_segments()` in [packages/nextclade/src/gene/cds.rs](../../packages/nextclade/src/gene/cds.rs), lines 242 to 309 (the remainder at line 272)
- The same function serves the gene map from Auspice JSON: [packages/nextclade/src/gene/auspice_annotations.rs](../../packages/nextclade/src/gene/auspice_annotations.rs), line 113

## Fix

- Take the period from the length of the circular landmark (GFF3 1.26, column 4 and 5 rule: an origin-crossing feature ends at "the position of the end + the length of the landmark feature")
- Split into nonempty pieces with a turn index, for any number of turns, and keep the total length
- Compute the phase of each piece from the coding length before it
- For a landmark that does not start at 1, report the CDS as not analyzable instead of guessing a period

## Validation

- Unit tests of the split: an exact multiple, three turns, a landmark that starts after 1, the phase of the second piece
- The same cases through the Auspice JSON path
