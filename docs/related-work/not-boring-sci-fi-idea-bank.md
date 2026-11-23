# Related-work note: Not Boring Sci-Fi Idea Bank

- **Issue**: [OnixResearch/research-lab#1](https://github.com/OnixResearch/research-lab/issues/1)
- **Evidence class**: Related-work note (with one explicitly separated source
  inspection of the live Google Sheet on 20 Nov 2026). Not a lab measurement
  and not an executed experiment.
- **Selection & default behavior**: Selected only by an explicit request
  (default-off). Does not define `research-lab`'s research purpose or first
  experiment lane, and does not change default lab behavior.
- **Current disposition**: Pin record only. No spreadsheet export was frozen
  into this repository, no overlap map was run, and no adapter or harness was
  added.

## Recorded pins

| Artifact | Identity / Pin |
| --- | --- |
| Reviewed `research-lab` tree | [`89e92aba04078a47aba82793817db1624c68a821`](https://github.com/OnixResearch/research-lab/tree/89e92aba04078a47aba82793817db1624c68a821) |
| Not Boring essay (Packy McCormick, 15 Aug 2023) | [Sci-Fi Idea Bank](https://www.notboring.co/p/sci-fi-idea-bank) |
| Method document (Google Doc) | [Building the Sci-Fi Idea Bank](https://docs.google.com/document/d/17gN6wouk0-IFd-3uiHZ7HEbpLz8Myf1neibF34uWnIU/edit?usp=sharing) |
| Source catalog | [Technovelgy](http://www.technovelgy.com/) (Bill Christensen's catalog of inventions from science-fiction books and movies) |
| Public spreadsheet (living Google Sheet, **not** a git revision) | Workbook [`1sBkJ8nZwyG_J1v_WLub-5RM4GhLWCf_b7ml8_qNgNsg`](https://docs.google.com/spreadsheets/d/1sBkJ8nZwyG_J1v_WLub-5RM4GhLWCf_b7ml8_qNgNsg/edit?gid=568223314#gid=568223314), main tab `Sci-Fi Idea Bank` (`gid=568223314`), Hivemind tab (`gid=2123015463`), observed 20 Nov 2026, 4:30 PM America/New_York |
| Quoted X post (`rauchg`, 19 Nov 2026, 10:28 AM America/New_York) | [x.com/rauchg/status/2123438391090147775](https://x.com/rauchg/status/2123438391090147775) ([`@rauchg`](https://x.com/rauchg)) |
| X reminder (`_grace_lily`, 20 Nov 2026, 11:20 AM America/New_York) | [x.com/_grace_lily/status/2123813810033312075](https://x.com/_grace_lily/status/2123813810033312075) ([`@_grace_lily`](https://x.com/_grace_lily)) |
| Author reply (`packyM`, 20 Nov 2026, 11:48 AM America/New_York) | [x.com/packyM/status/2123820720966811982](https://x.com/packyM/status/2123820720966811982) ([`@packyM`](https://x.com/packyM)) |

**Moving-tip pin rule**: The Google Sheet is a live document, not an immutable
revision. A later Google Sheet tip is **not** this pin unless issue `#1` and
this note are updated with a frozen export identity.

## Context and routing provenance

On 20 Nov 2026, 11:20 AM America/New_York, [`_grace_lily`](https://x.com/_grace_lily)
posted a reminder that the Sci-Fi Idea Bank exists
([post](https://x.com/_grace_lily/status/2123813810033312075)), quoting
[`rauchg`](https://x.com/rauchg) on 19 Nov 2026, 10:28 AM America/New_York
("Work backwards from science fiction. We can build anything now",
[post](https://x.com/rauchg/status/2123438391090147775)) and linking Packy
McCormick's 15 Aug 2023 Not Boring essay
[Sci-Fi Idea Bank](https://www.notboring.co/p/sci-fi-idea-bank).
[`packyM`](https://x.com/packyM) replied at 11:48 AM America/New_York the same
day ("Its time has come!",
[post](https://x.com/packyM/status/2123820720966811982)).

**Duplicate check (20 Nov 2026)**: `OnixResearch` and `brittonr` were searched
for `Sci-Fi Idea Bank`, `Technovelgy`, `Not Boring`, and `science fiction`; no
existing issue covered this catalog.

## Author claims (unverified — not lab results or targets)

All figures, classifications, and attributions below are Packy McCormick's
2023 essay claims and are **unverified here**. Per the
[experiment protocol](../experiment-protocol.md), keep `Built?` labels,
percentages, and product credits strictly as author claims; do **not** import
them as lab results or pass-or-fail acceptance targets.

- McCormick states he built a spreadsheet of `3,567` sci-fi ideas pulled from
  [Technovelgy](http://www.technovelgy.com/) and annotated each idea with
  whether it had been built, when, by whom, what the product was, notes, and a
  bits-or-atoms label.
- He reports that `26%` of the ideas had been built (`936`, leaving `2,630`),
  and that bits ideas (`32.4%`) were more likely to have been built than atoms
  ideas (`23.7%`).
- He reports that the main sheet is locked, with an editable `Hivemind` sheet
  for corrections.
- He states that the fill was performed with ChatGPT and Claude, that Claude
  missed items, and that product credit is sometimes broad rather than
  specific.
- His method write-up is recorded at
  [Building the Sci-Fi Idea Bank](https://docs.google.com/document/d/17gN6wouk0-IFd-3uiHZ7HEbpLz8Myf1neibF34uWnIU/edit?usp=sharing).

## Source inspection (20 Nov 2026 — not a lab measurement)

Observed 20 Nov 2026, 4:30 PM America/New_York on workbook
`1sBkJ8nZwyG_J1v_WLub-5RM4GhLWCf_b7ml8_qNgNsg`:

- **Main tab**: `Sci-Fi Idea Bank` (`gid=568223314`).
- **Observed columns**: `Date`, `Device Name`, `Novel`, `Author`,
  `Description`, `Built?`, `By Whom?`, `Product`, `First Year Made`,
  `Additional Details`, `Bits or Atoms?`, and `Companies Working on This`.
- **Observed row count**: `3,746` named idea rows on the main tab — exceeding
  the `3,567` named in the 2023 essay, confirming that the live sheet drifts
  and that any later work must freeze an export rather than read a moving tip.
- **Hivemind tab**: `gid=2123015463`.

This observation is **source inspection only**, not a lab measurement.

## Boundary for a later default-off overlap map (not executed here)

No experiment lane is opened by this note. Per [`README.md`](../../README.md),
[`docs/roadmap.md`](../roadmap.md), and [`openspec/README.md`](../../openspec/README.md):

1. Wait until `research-lab`'s research purpose is written and reviewed.
2. Keep any follow-up **default-off** (explicit request only) and specified in
   a reviewed OpenSpec change before adding any script, adapter, or harness.
3. A later default-off, measure-first slice may:
   - Freeze one bounded export of `bits`-tagged ideas that name computing,
     systems, or memory topics (recording exact export provenance rather than
     following a moving tip).
   - Map every row in that bounded population to either a named Onix
     repository or explicitly to `unmatched` or `unsupported` (complete
     population reporting; no silent omissions).
   - Stop. A paperwork-only result is complete; fields that do not apply to a
     paperwork-only check remain explicitly inapplicable per the
     [experiment protocol](../experiment-protocol.md).
4. **Hard boundaries**:
   - Do **not** vendor Technovelgy or the Google Sheet into `research-lab`.
   - Do **not** add an adapter or harness in this issue.
   - Do **not** take over sibling labs (`maker-lab`, `inference-lab`,
     `rsi-lab`, `memory-lab`, `systems-lab`, or others) or any project
     repository.

## Non-goals

- Defining this lab's research focus or opening its first experiment lane.
- Reproducing the author's `26%` built figure, or the bits versus atoms rates,
  as a lab measurement.
- Building a sci-fi device, editing the `Hivemind` sheet, or treating the
  catalog as a product roadmap.
- Taking over `maker-lab`, `inference-lab`, `rsi-lab`, `memory-lab`,
  `systems-lab`, or any project repository.
