# SIB logos predate the 2023 SIB brand

## Problem

SIB Swiss Institute of Bioinformatics changed its logo in 2023 to a flat red emblem (`#E30613`) whose molecule ends extend past the edge of the emblem. Nextclade Web still shows the earlier artwork in two places:

- **Footer**: `sib.logo.svg` is the logo from before 2023, with a red radial gradient and the molecule inside the emblem
- **Title mark**: `sib.addon.svg`, the SIB mark at the top right of the "Nextclade" title, fills the shape with pure red (`#ff0000`) and keeps the molecule inside the rounded square

SIB's portfolio page lists resource logos in variants named `*_no-addon_*`, so SIB Resources appear to carry an SIB "add-on" mark on their own logo. No public SIB document shows the current design of that add-on.

SIB publishes the current logo and emblem at https://www.sib.swiss/about/who-we-are (license CC BY-NC-ND 4.0), and the brand book at https://sib.swiss/sites/default/files/2024-02/2024-SIB-brandbook.pdf.

## Code

- Footer logo: [packages/nextclade-web/src/assets/img/sib.logo.svg](../../packages/nextclade-web/src/assets/img/sib.logo.svg), used in [packages/nextclade-web/src/components/Layout/Footer.tsx#L109-L111](../../packages/nextclade-web/src/components/Layout/Footer.tsx#L109-L111)
- Title mark: [packages/nextclade-web/src/assets/img/sib.addon.svg](../../packages/nextclade-web/src/assets/img/sib.addon.svg), used in [packages/nextclade-web/src/components/Main/Title.tsx#L64-L79](../../packages/nextclade-web/src/components/Main/Title.tsx#L64-L79)

## Fix

Replace `sib.logo.svg` with the 2023 emblem in SVG form from SIB. Ask SIB communications (communication@sib.swiss) for the current resource add-on artwork before changing `sib.addon.svg`.
