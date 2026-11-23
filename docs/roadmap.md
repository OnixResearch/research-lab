# Research roadmap

## 1. Keep the lab a planning and evidence surface

Write the charter, protocol and first related-work notes before any adapter or
harness. Do not treat a vendor write-up, an X post or a marketing figure as a
lab result. Do not import those figures as targets.

The lab's research focus is TBD. Do not add a first experiment lane until that
purpose is written and reviewed. Recorded default-off related-work notes live
under [related-work/](related-work/README.md); they are reference pins only and
do not define the lab's purpose or first lane.

## 2. Define the first research lane only after the charter is filled in

The first research lane will be a default-off protocol with a frozen fixture,
a pinned baseline, independent correctness conditions and finite resource
limits. Specify the check and its publication rules in an OpenSpec change,
then review that change before writing a harness.

## 3. Extend only for named consumers

Each new lane needs a named consumer, a pinned baseline, independent
correctness conditions and finite resource limits. The lab does not invent
hardware, vendor accounts or production dependencies.

No roadmap item creates a production dependency, a procedure or a
qualification automatically.
