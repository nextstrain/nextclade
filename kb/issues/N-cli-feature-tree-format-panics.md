# The text output of `read-annotation --feature-tree` can panic on deep or non-ASCII annotations

## Problem

The text formatter of the feature tree has two arithmetic defects:

- It subtracts the indentation of each level from the name width with unsigned arithmetic: `max_name_len - INDENT * depth`, where `max_name_len` is at most 50. A valid hierarchy deep enough for the indentation to pass the width underflows: a debug build panics, and a release build wraps to a huge width
- `truncate_right` cuts a string at a byte offset (`&s[..allowed_len]`). A feature name with a multi-byte UTF-8 character at the cut position panics in every build. GFF3 values can hold any UTF-8 text after decoding

## Code

- [packages/nextclade/src/features/feature_tree_format.rs](../../packages/nextclade/src/features/feature_tree_format.rs), line 125: the width subtraction
- [packages/nextclade/src/utils/string.rs](../../packages/nextclade/src/utils/string.rs), lines 84 to 99: `truncate_right`

## Fix

- Use a saturating width with a minimum, and cut strings at character boundaries (`truncate_left` has the same byte-offset pattern and needs the same check)

## Validation

- Unit test: `truncate_right` on a name with a multi-byte character at the cut position, and the formatter on a hierarchy deeper than the width allows
