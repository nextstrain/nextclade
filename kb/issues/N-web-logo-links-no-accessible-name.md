# Footer logo links have no accessible name

## Problem

The footer of Nextclade Web shows five partner logos (Neher lab, Biozentrum, SIB, Bedford lab, Fred Hutch), each as a link that contains only an inline SVG. The SVG files have no `<title>`, and the links have no `aria-label` or `title`. Screen readers therefore announce each link only by its URL, for example `link https://www.sib.swiss/`, and a person who uses one cannot tell which organization a link leads to. This fails WCAG 2.2 success criteria 2.4.4 (link purpose) and 4.1.2 (name, role, value).

The accessibility tree of the main page of clades.nextstrain.org (v3.30.0) shows the five links with a URL and no name.

## Code

- Footer links: `function Footer()` ([packages/nextclade-web/src/components/Layout/Footer.tsx#L100-L120](../../packages/nextclade-web/src/components/Layout/Footer.tsx#L100-L120))
- Link component: `LinkExternal` ([packages/nextclade-web/src/components/Link/LinkExternal.tsx](../../packages/nextclade-web/src/components/Link/LinkExternal.tsx))

## Fix

Give each logo link the full name of its organization as its accessible name, for example `aria-label="SIB Swiss Institute of Bioinformatics"`, or add a `<title>` to each logo SVG.
