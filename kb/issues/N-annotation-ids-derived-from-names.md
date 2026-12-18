# Genome annotation reader derives feature IDs from names

## Problem

When a GFF3 row has no `ID` attribute, Nextclade uses its name (from the name attribute lists, for example `Name`, `gene`, `locus_tag`) as its ID, and else `Feature #{index}`. The derived ID serves grouping of rows into one feature, `Parent` lookup and the lookup of the landmark of a sequence. GFF3 says that rows without `ID` are separate features (GFF3 1.26, column 9, `ID`), so this deviates from the specification:

- a CDS row with `ID=C` and an adjacent CDS row with only `Name=C` become one CDS with two segments (probe with a CLI build, both row orders, exit 0)
- a `Parent=C` value links to a row that has only `Name=C`

Ending the name fallback changes Nextclade's results: in the example above the two rows become CDS `C` and a second CDS labeled `C`, and the gene map then fails its unique-name check. No dataset annotation in `nextclade_data` relies on the fallback for `Parent` links (0 `Parent` values that name no `ID`).

## Code

- `fn Feature::from_gff_record()` in [packages/nextclade/src/features/feature.rs](../../packages/nextclade/src/features/feature.rs), lines 55 to 62
- Grouping of adjacent rows by this ID in [packages/nextclade/src/features/feature_tree.rs](../../packages/nextclade/src/features/feature_tree.rs), lines 230 to 235

## Fix options

- **Keep**: document the rule as a deviation of Nextclade's annotation reader
- **Stop deriving IDs from names**: rows without `ID` stay separate features; files that rely on the fallback then fail with a clear error that names both rows

## Validation

- Unit tests: `ID=C` next to `Name=C` in both orders; a `Parent` value that names only a `Name`
