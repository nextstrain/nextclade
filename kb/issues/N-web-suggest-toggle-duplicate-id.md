# "Suggest automatically" toggle has no accessible name in the "Multiple datasets" tab

## Problem

The main page mounts both dataset tabs ("Single dataset" and "Multiple datasets") and hides the inactive one. Each tab renders the "Suggest automatically" toggle with the same element id, `toggle-suggest-datasets`, so the page holds two `<input>` elements with one id. The toggle's `<label for="toggle-suggest-datasets">` resolves to the first input in the document, which is the input in the "Single dataset" tab.

- "Single dataset" tab: the checkbox is named "Suggest automatically"
- "Multiple datasets" tab: the visible checkbox has an empty accessible name, because its label points to the hidden input of the other tab. A screen reader announces an unlabeled checkbox

Observed on clades.nextstrain.org (Wed 16 Dec 2026) with the Chrome accessibility tree (`Accessibility.getFullAXTree`).

Both inputs control the same Recoil atom, so a click on the label text in the "Multiple datasets" tab still switches the setting.

## Code

- Fixed id: [packages/nextclade-web/src/components/Main/SuggestionPanel.tsx#L158](../../packages/nextclade-web/src/components/Main/SuggestionPanel.tsx#L158)
- Label with `htmlFor`: [packages/nextclade-web/src/components/Common/Toggle.tsx#L51](../../packages/nextclade-web/src/components/Common/Toggle.tsx#L51)
- Render sites: [packages/nextclade-web/src/components/Main/SectionDatasetSingle.tsx#L58](../../packages/nextclade-web/src/components/Main/SectionDatasetSingle.tsx#L58), [packages/nextclade-web/src/components/Main/SectionDatasetMulti.tsx#L42](../../packages/nextclade-web/src/components/Main/SectionDatasetMulti.tsx#L42)

## Fix direction

Give each toggle instance a unique id, for example with `useId()` inside `Toggle` instead of the `identifier` prop, so every label points to its own input.
