# Research roadmap

`research-lab` owns Onix Research's **Autonomous Cross-Vault Reconciliation, Contradiction Detection & Hypothesis Discovery Engine** using **Cairn** (`.cairn/`), **Mneme**, **Datalog**, and **Egglog (E-Graph Equality Saturation)**.

## 1. Lane 1 — `vault-reconciler-v1` (Active)

Build and verify a zero-dependency, `#![forbid(unsafe_code)]`, pure-Rust cross-vault reconciliation and hypothesis engine specified in [`.cairn/specs/vault-reconciler-v1/spec.md`](../.cairn/specs/vault-reconciler-v1/spec.md):

- **Deterministic Ingestion (`mneme_ingest`):** Parse committed `rsi-lab/docs/vault/*.adoc` notes, retained evidence across sibling Onix labs (`environment-lab`, `inference-lab`, `data-lab`, `memory-lab`, `systems-lab`, `campaign`), local sibling repo headers, optional read-only live `mneme` workspace snapshots, and explicitly separated `org_repo_capability_catalog` entries.
- **Semi-Naive Datalog Fixpoint (`datalog`):** Evaluate recursive provenance and stratified negation rules (`retracted_transitive`, `superseded_transitive`, `active_claim`, `contradiction_pair`, `resolved_supersession`, `stale_belief`, `failure_bridge`, `novel_hypothesis`) and export standard `.dl` artifacts.
- **Egglog E-Graph Equality Saturation (`egraph`):** Saturate algebraic and architectural rewrite rules bridged from Datalog `failure_bridge` facts, extract minimal-cost non-redundant hybrid architectures, and export standard `.egg` artifacts.
- **Evidence & Path Discipline:** Enforce zero host-local paths (`/home/`, `/Users/`, `/root/`, `/nix/store/`), refuse to overwrite existing output directories, publish `COMPLETE` strictly last, and archive compact reviewed snapshots under `evidence/`.

## 2. Lane 2 — Cairn Hypothesis Proposals & Consumer Handoffs

Emit structured, reviewable Cairn change proposals under `.cairn/changes/` for top cross-lab hypotheses (`proposal.md`, `design.md`, `tasks.md`) with exact provenance links, evidence class tags, and named consumer ownership. Proposals remain default-off until the owning sibling lab reviews and executes an independent experiment under its own protocol.

## 3. Lane 3 — Valence Evidence IR & Live Mneme Consolidation Bridges

- Bind exported reconciliation reports to `valence` Evidence IR identities (stable BLAKE3 receipts and explicit non-claim fields) once pinned.
- Bridge Datalog contradiction/supersession detections to read-only `mneme memory conflicts` and `mneme memory consolidate` proposal workflows without mutating external vaults automatically.
- Keep all external literature and org capability links strictly separated from independently measured lab results per [experiment-protocol.md](experiment-protocol.md).
