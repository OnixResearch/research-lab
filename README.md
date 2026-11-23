# Research Lab

Onix Research experiments lab. The lab's research focus is TBD and should be
filled in before any experiment lane is specified.

The lab turns bounded research workloads into correctness evidence,
measurements and adoption decisions for named consumers.

## Current state

This repository is a planning skeleton. There is no executable experiment and
no retained run evidence yet. Work stays measure-first and default-off. Vendor
write-ups, X posts and marketing figures are related work, not lab results, and
are never imported as targets.

The first research lane is not defined yet. No adapter or harness is added
until the lab's purpose is written, a protocol is specified and reviewed, and
a pinned workload exists.

## Ownership

| Repository | Owns |
| --- | --- |
| **Research Lab** | Research fixtures, research adapters, measurement protocols and retained evidence for the scope assigned to this lab |
| Named consumers | Product practice and whether to adopt a lab finding |

A lab report is evidence for a consumer decision, not authority to change a
product. Sibling Onix labs retain their existing scopes. This lab should not
absorb work those repositories already own.

## Start here

- [Experiment and evidence protocol](docs/experiment-protocol.md)
- [Roadmap](docs/roadmap.md)
- [Related-work notes](docs/related-work/README.md) (default-off pins only; not experiment lanes or lab results)
- [OpenSpec change structure](openspec/README.md)

Generated runs belong in ignored `runs/`; compact reviewed records belong in
`evidence/`. New experiments use the OpenSpec change structure. No experiment
adapter or harness is added until its change is reviewed.
