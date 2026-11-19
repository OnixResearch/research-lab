# Experiment protocol

## Evidence classes

Keep source inspection, related-work notes, authored fixtures, comparisons,
and independent measurements distinct. A vendor write-up or X post can
motivate a lane. It is not a lab measurement and it does not supply a target.

There is no passing experimental result until a reviewed adapter or harness
executes against a frozen fixture. The planning skeleton in this repository
establishes questions and publication rules only.

## Exact inputs before comparisons

A comparable run identifies the lab source revision, dirty-tree disposition,
fixture or workload identities, and the assumptions used. A product name or
moving branch name alone is insufficient.

Unknown fields stay unknown. A development run with incomplete provenance may
help debugging but cannot become a qualified comparison by adding a label
later. Fields that do not apply to a paperwork-only check are explicitly
inapplicable, not invented identities. Identifiers and measurements are
different facts.

## Correctness before scores, speed or cost

Freeze the fixture, the assumption list and the pass-or-fail rule before
looking at results. Required consistency gates pass before any accuracy,
speed, cost or throughput claim.

No score, duration, or other figure from a vendor write-up or X post is used
as a threshold or as a lab result. A published number from another paper is
not a substitute for an independently re-run baseline under the same
protocol. Report complete populations, including unsupported, incomplete and
failed cases. A missing input or an unpinned identity cannot disappear from
the denominator.

## Out-of-scope work until reviewed

Physical trials, vendor accounts and other external procedures are out of
scope until a reviewed change says otherwise. When they are added, predeclare
the instrument or service, trial count, inspection method and decision
thresholds. An untested case is unsupported, not implied success.

## Publication

Write each run to a new caller-selected directory under ignored `runs/`; never
overwrite an earlier trial. Retain inputs and provenance, outcomes, raw
samples when measured, and a human-readable summary. Publish `COMPLETE`
last. Always read the report's outcome separately from the marker. Publication
completeness is not experiment success.

Commit only compact reviewed evidence with exact provenance and limitations.
Private data, credentials, vendor accounts and raw logs stay outside source.
Report which commands and cohorts actually ran.
