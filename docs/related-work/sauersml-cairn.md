# Related-work note: SauersML/Cairn claim-graph compiler

- **Issue**: [OnixResearch/research-lab#2](https://github.com/OnixResearch/research-lab/issues/2)
- **Evidence class**: Related-work note (source pin and namesake
  disambiguation). Not a lab measurement, not an executed compile, and not a
  fixture.
- **Selection & default behavior**: Selected only by an explicit request
  (default-off). Does not define `research-lab`'s research purpose or first
  experiment lane, and does not change default lab behavior.
- **Current disposition**: Pin record only. No SauersML graph was compiled, no
  fixture was added to this repository, and no standing adapter was added.

## Recorded pins

| Artifact | Identity / Pin |
| --- | --- |
| Reviewed `research-lab` tree | [`89e92aba04078a47aba82793817db1624c68a821`](https://github.com/OnixResearch/research-lab/tree/89e92aba04078a47aba82793817db1624c68a821) |
| Source URL as routed (23 Nov 2026, lowercase) | [https://github.com/SauersML/cairn](https://github.com/SauersML/cairn) |
| Canonical GitHub repository | [SauersML/Cairn](https://github.com/SauersML/Cairn) |
| Pinned commit | [`6d1569de034a1ccc5cdc26880780b21442fe2bed`](https://github.com/SauersML/Cairn/commit/6d1569de034a1ccc5cdc26880780b21442fe2bed) (`Apache-2.0`; pushed 10 Sep 2026, 11:18 AM America/New_York) |
| Live demo site | [https://sauersml.github.io/Cairn/](https://sauersml.github.io/Cairn/) |
| Distinct Onix project (namesake, **not** this tool) | [OnixResearch/cairn](https://github.com/OnixResearch/cairn) |
| Existing related-work bound in `research-lab` | [Issue #1](https://github.com/OnixResearch/research-lab/issues/1) ([Not Boring Sci-Fi Idea Bank](not-boring-sci-fi-idea-bank.md)) |

**Duplicate check (23 Nov 2026)**: `OnixResearch` and `brittonr` issues were
searched for `SauersML`, `"unknown facts"`, and `"build targets are unknown"`.
No existing issue covered `SauersML/Cairn`. Mentions of `cairn` in `kiln`,
`noble-lang`, and `OnixResearch/cairn` itself refer to the Onix lifecycle-gate
tool.

## Author claims (unverified — from pinned README, not lab results)

All behavioral descriptions below come from the upstream README at
`6d1569de034a1ccc5cdc26880780b21442fe2bed` and are **unverified author claims**
here. Per the [experiment protocol](../experiment-protocol.md), keep the
author's description of computed status strictly as an author claim; do **not**
import author graph sizes, timing figures, or demo-site status counts as lab
results or targets.

- Described by the author as a Python compiler for a long-running research
  program: *"a build system whose build targets are unknown facts."*
- Claims and routes live as Markdown under `research/`. A route is described as
  a justified implication from a list of required claims to a target claim.
- `cairn check` is described as compiling the graph and computing `ESTABLISHED`
  or `OPEN` status (the author states status is never declared in source).
- `cairn frontier` is described as reporting open holes.
- The author states the compiler does not call a model and does not schedule
  work.
- Uncommitted machine state (compile cache, generated site, advisory locks,
  telemetry) is written under a local `.cairn/` directory, which the upstream
  README says must never be committed.
- Program-wide leases live under the XDG state home, keyed off the git remote,
  not under that local `.cairn/` directory.

Computed `ESTABLISHED` status is a graph-compiler status claim, **not** a
formal proof (never treat it as a Lean or Verus proof).

## Namesake disambiguation and `.cairn/` collision hazard

`SauersML/Cairn` is a **namesake**, **not** the same tool as
[OnixResearch/cairn](https://github.com/OnixResearch/cairn) and **not** a fork
of it. `OnixResearch/cairn` is the earlier project.

| Dimension | `SauersML/Cairn` (external namesake) | `OnixResearch/cairn` (Onix lifecycle-gate tool) |
| --- | --- | --- |
| Role | Claim-graph compiler treating unknown facts as build targets | Deterministic lifecycle-gate CLI (Nickel policy, deterministic receipts) in `noble-lang`, `kiln`, and other Onix trees |
| Language | Python | Rust |
| Shared traits | Name (`cairn`), `Apache-2.0` license, `.cairn/` path string | Name (`cairn`), `Apache-2.0` license, `.cairn/` path string |
| `.cairn/` layout & git policy | Uncommitted local machine state (compile cache, generated site, advisory locks, telemetry); upstream says **never commit** | **Committed** `.cairn/specs`, `.cairn/changes`, and `.cairn/archive` trees |
| Claim-graph compilation | Author-claimed primary function | Does **not** compile a claim graph and does **not** treat unknown facts as build targets |

### Mandatory isolation and boundary rules

1. **No shared working tree**: The two `.cairn/` layouts would collide if both
   tools were run in the same checkout. Do **not** run `SauersML/Cairn` and
   `OnixResearch/cairn` in one working tree.
2. **Isolate SauersML state**: Any later smoke in `research-lab` MUST isolate
   SauersML `.cairn/` cache, site output, advisory locks, and telemetry
   completely away from Onix `.cairn/specs`, `.cairn/changes`, and
   `.cairn/archive` trees (and isolate `XDG_STATE_HOME` so program-wide leases
   do not leak into host state).
3. **Never commit SauersML `.cairn/` state**: Do **not** commit SauersML cache
   or generated site output.
4. **No disruption to Onix tooling**: Do **not** replace, wrap, or rename
   `OnixResearch/cairn`, and do **not** change `noble-lang`, `kiln`, or other
   consumer layouts.

## Boundary for a later default-off smoke (not executed here)

No experiment lane is opened by this note. Per [`README.md`](../../README.md),
[`docs/roadmap.md`](../roadmap.md), and [`openspec/README.md`](../../openspec/README.md):

1. Wait until `research-lab`'s research purpose is written and reviewed.
2. Keep any follow-up **default-off** (explicit request only) and specified in
   a reviewed OpenSpec change before adding fixtures, adapters, or harnesses.
3. A later default-off, measure-first slice may:
   - Pin the Python CLI at `6d1569de034a1ccc5cdc26880780b21442fe2bed`.
   - Run `cairn check` and `cairn frontier` inside an isolated workspace (never
     in an Onix `.cairn/` checkout, with isolated `XDG_STATE_HOME`) on a tiny
     isolated fixture graph or on the upstream example.
   - Record only whether the compiler accepts the graph and what
     `cairn frontier` reports, then stop.
   - A paperwork-only result is complete. Author status counts remain
     non-results; inapplicable fields stay explicitly inapplicable per the
     [experiment protocol](../experiment-protocol.md).
4. This issue adds **no standing adapter** and **no fixture**.

## Non-goals

- Defining this lab's research focus or opening its first experiment lane.
- Replacing `OnixResearch/cairn`, or treating `SauersML/Cairn` as a drop-in for
  committed `.cairn/specs` trees.
- Treating computed `ESTABLISHED` status as a Lean or Verus proof.
- Importing author graph sizes, timing figures, or demo-site status as lab
  results.
