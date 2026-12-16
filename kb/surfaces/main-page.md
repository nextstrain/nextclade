# Main page (`/`)

The landing page of Nextclade Web: title block, the sequence input card, and the dataset card.

## Who opens it

- People who analyze sequences: they arrive from a bookmark, a link with URL parameters, the Nextstrain site, a publication, or the "Start" breadcrumb after a run
- People who evaluate the tool or check its affiliations (partners, funders, SIB Swiss Institute of Bioinformatics)

## Use cases, ranked

1. Run an analysis: provide sequences, choose a dataset, press Run. Most frequent; a miss blocks the task. Evidence: the two cards are the only controls of the page
2. Come back from the results to add data. The sequence card grows with the list of added inputs. Evidence: "Add more sequence data" state of the card
3. Learn what the tool is and who makes and supports it (assumption, not measured)
4. See the SIB portfolio statement and the partner logos. Rare; required by SIB for its resources
5. Read the exact version, commit, build, and branch for a bug report. Rare
6. Read the copyright notice. Rare

Measured on a 1366x768 screen (1366x657 inside the browser): with a dataset selected, the cards end about 115 px above the bottom of the page area; with sequences added, about 63 px above it. The two cards must stay complete on the first screen; the page may scroll below them.

## Decisions

- No page has a pinned footer. Only the main page and the About page have a footer, as normal page content at the end of the page. The footer sits on the bottom edge of the screen when the page is short and follows the content when the page scrolls
- The About page shows the team credits, so it carries the same footer as the main page. Its own NIH grant sentence leaves the team credits, because the footer below repeats it
- The footer takes the layout of the nextstrain.org footer: a thin rule over the content column, then centered lines in one text size (0.75rem, the size of the current footer), from top to bottom:
  1. "Nextclade is part of Nextstrain, which is supported by", with "Nextstrain" linked to https://nextstrain.org
  2. The partner logos of the nextstrain.org footer, in its order and at its widths: Fred Hutch, University of Basel, NIH, Bill & Melinda Gates Foundation, SIB, Open Science Prize, Biozentrum. The SIB logo is the 2023 version. Each logo link has the partner's name as its accessible name
  3. "Nextclade is part of SIB's portfolio of open databases and software tools", with "SIB's portfolio" linked to https://www.sib.swiss/activities/open-software-and-databases
  4. The NIH grant sentence of the About page (grant U24AI183840, Pathogen Data Network)
  5. The copyright line
- The caption of line 1 keeps the logo row accurate: the logos are Nextstrain's supporters, and some of them, such as the Open Science Prize of 2017, predate Nextclade
- The logo row has no lab logos: the Neher Lab and the Bedford Lab appear through their institutions and in the About page's team credits
- NIH logo: the row keeps the NIH logo, as nextstrain.org does. The NIH logo is for Government use only and not for grantees without prior approval by the NIH Office of Communications and Public Liaison (NIH Manual Chapter 1186), so the product release needs that approval, or a confirmation that the approval of Nextstrain covers Nextclade
- The SIB mark beside the "Nextclade" title stays. SIB's portfolio page lists resource logos in variants without an SIB "add-on", so SIB Resources appear to carry this mark on their logo
- The version text under the title opens a popover with the version, commit, build (when set), and branch; these details leave the footer. The commit links to the commit on GitHub, and a "Release notes" link opens https://github.com/nextstrain/nextclade/blob/release/CHANGELOG.md
