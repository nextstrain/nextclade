# SIB mark beside the title predates the 2023 SIB brand

## Problem

SIB Swiss Institute of Bioinformatics changed its logo in 2023 to a flat red emblem (`#E30613`) whose molecule ends extend past the edge of the emblem. The SIB mark at the top right of the "Nextclade" title on the main page still shows the earlier artwork: `sib.addon.svg` fills the shape with pure red (`#ff0000`) and keeps the molecule inside the rounded square.

SIB's portfolio page lists resource logos in variants named `*_no-addon_*`, so SIB Resources appear to carry an SIB "add-on" mark on their own logo. No public SIB document shows the current design of that add-on.

SIB publishes the current logo and emblem at https://www.sib.swiss/about/who-we-are (license CC BY-NC-ND 4.0), and the brand book at https://sib.swiss/sites/default/files/2024-02/2024-SIB-brandbook.pdf.

## Code

- Title mark: [packages/nextclade-web/src/assets/img/sib.addon.svg](../../packages/nextclade-web/src/assets/img/sib.addon.svg), used in `function Title()` ([packages/nextclade-web/src/components/Main/Title.tsx](../../packages/nextclade-web/src/components/Main/Title.tsx))

## Fix

Ask SIB communications (communication@sib.swiss) for the current resource add-on artwork, then replace `sib.addon.svg`.
