# Research Lab

Onix Research's **Autonomous Cross-Vault Reconciliation, Contradiction Detection & Hypothesis Discovery Engine**, built on **Cairn** (`.cairn/`), **Mneme**, **Datalog** (semi-naive fixed-point with stratified negation), and **Egglog** (e-graph equality saturation).

The lab turns committed research vaults, retained cross-lab evidence records, and repo capability boundaries into deterministic reconciliation audits, contradiction/retraction graphs, cost-minimized hybrid architecture extractions, and Cairn-tracked hypothesis proposals for named Onix consumers.

## Scope & Architecture

- **Lifecycle governance:** **Cairn** (`.cairn/specs/`, `.cairn/changes/`, `.cairn/archive/`) replaces OpenSpec as the lab's active specification and change workflow.
- **Engine (`#![forbid(unsafe_code)]`, zero external crate dependencies, pure Rust std):**
  1. **`mneme_ingest`:** Deterministically ingests committed `rsi-lab/docs/vault/*.adoc` notes, retained sibling-lab evidence summaries (`environment-lab`, `inference-lab`, `data-lab`, `memory-lab`, `systems-lab`, `campaign`, plus locally present sibling repos and explicitly-tagged org capability catalog links), and optional read-only live `mneme` workspace snapshots (gracefully degrading offline).
  2. **`datalog`:** Pure-Rust semi-naive Datalog fixed-point evaluator with recursive rules and stratified negation (`retracted_transitive`, `superseded_transitive`, `active_claim`, `contradiction_pair`, `resolved_supersession`, `stale_belief`, `failure_bridge`, `novel_hypothesis`), exporting standard `.dl` sources.
  3. **`egraph`:** Pure-Rust Egglog-style e-graph equality saturation engine (union-find e-classes, hash-consed e-nodes, congruence-closure `rebuild`, conditional Datalog-to-e-graph rewrite rules, and bottom-up minimal-cost AST extraction) over Onix RSI and systems architecture terms, exporting standard `.egg` sources.
  4. **CLI (`research-lab reconcile`):** Strictly read-only over sibling repos, refuses to overwrite existing output directories, enforces zero host-local paths in outputs, and writes `RECONCILIATION_AND_HYPOTHESES.json`, `HYPOTHESES.md`, `datalog_facts.dl`, `egglog_rules.egg`, optional Cairn hypothesis proposals, and `COMPLETE` (published strictly last).

## Quick Start

```bash
cargo test
cargo run --release -- reconcile \
  --rsi-lab /path/to/rsi-lab \
  --onix-root /path/to/OnixResearch \
  --out runs/reconcile-sample
```

Optional read-only live Mneme workspace or pre-captured snapshot flags:
- `--mneme-workspace <DIR>` (invokes read-only `mneme workspace status/snapshot` if `mneme` is on `PATH`; degrades gracefully if offline)
- `--mneme-snapshot <FILE>` (consumes a pre-captured `mneme workspace snapshot` JSON file)
- `--cairn-changes-out <DIR>` (emits structured Cairn hypothesis change proposals for the top novel cross-lab hypotheses)

## Ownership & Evidence Hygiene

| Repository | Owns |
| --- | --- |
| **Research Lab** | Cross-vault reconciliation engine, Datalog/Egglog hypothesis discovery, Cairn hypothesis proposals, and retained reconciliation evidence |
| Named consumers (`rsi-lab`, `environment-lab`, `memory-lab`, `data-lab`, `inference-lab`, `systems-lab`, `campaign`, etc.) | Execution of proposed experiments, product practice, and adoption decisions |

A lab report is evidence and hypothesis input for a consumer decision, not authority to modify a sibling repository or promote a production checkpoint. Evidence classes (`vault_note`, `measured_evidence`, `mneme_workspace`, `local_repo_inspection`, and `org_repo_capability_catalog`) are kept strictly distinct per [docs/experiment-protocol.md](docs/experiment-protocol.md).

## Start here

- [Cairn specification: `vault-reconciler-v1`](.cairn/specs/vault-reconciler-v1/spec.md)
- [Experiment and evidence protocol](docs/experiment-protocol.md)
- [Roadmap](docs/roadmap.md)
- [Related-work notes](docs/related-work/README.md) (default-off pins only; not experiment lanes or lab results)
- [Retained reconciliation evidence](evidence/reconcile-20261127/HYPOTHESES.md)

Generated runs belong in ignored `runs/`; compact reviewed records belong in `evidence/`. New research lanes and hypotheses use Cairn under `.cairn/`.
