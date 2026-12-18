# Research Lab

Onix Research's **Autonomous Cross-Vault Reconciliation, Contradiction Detection & Hypothesis Discovery Engine**, built on **Cairn** (`.cairn/`), **Mneme**, **Datalog** (semi-naive fixed-point with stratified negation), and **Egglog** (e-graph equality saturation).

The lab turns committed research vaults, retained cross-lab evidence records, and repo capability boundaries into deterministic reconciliation audits, contradiction/retraction graphs, cost-minimized hybrid architecture extractions, and Cairn-tracked hypothesis proposals for named Onix consumers.

## Scope & Architecture

- **Lifecycle governance:** **Cairn** (`.cairn/specs/`, `.cairn/changes/`, `.cairn/archive/`) replaces OpenSpec as the lab's active specification and change workflow.
- **Engine (`#![forbid(unsafe_code)]`, zero external crate dependencies, pure Rust std):**
  1. **`mneme_bridge` (`MnemeCliBridge`):** Read-only live subprocess bridge to the real `mneme` CLI (`mneme-core` / `mneme-memory` / `mneme-datalog`) via `--mneme-vault <DIR>`, querying `workspace status`, `workspace snapshot`, `memory beliefs`, `memory conflicts`, `memory corroboration`, and `document extract` with explicit `mneme_native_cli` provenance labeling and clean `--offline` zero-dep fallback for hermetic tests.
  2. **`mneme_ingest`:** Deterministically ingests committed `rsi-lab/docs/vault/*.adoc` notes (`00..42`, Sprints 1–5 including Waves Z7–Z9, X6–X7, Y7–Y8, and E1–E4), retained sibling-lab evidence summaries (`environment-lab`, `inference-lab`, `data-lab`, `memory-lab`, `systems-lab`, `campaign`, plus locally present sibling repos and explicitly-tagged org capability catalog links), and live `mneme_bridge` records.
  3. **`datalog`:** Pure-Rust semi-naive Datalog fixed-point evaluator with recursive rules and stratified negation (`retracted_transitive`, `superseded_transitive`, `active_claim`, `contradiction_pair`, `resolved_supersession`, `stale_belief`, `failure_bridge`, `novel_hypothesis`), clearly separated (`research_lab_cross_repo_datalog`) from native Mneme beliefs/conflicts (`mneme_native_cli`), exporting standard `.dl` sources.
  4. **`egraph`:** Pure-Rust Egglog-style e-graph equality saturation engine (union-find e-classes, hash-consed e-nodes, congruence-closure `rebuild`, conditional Datalog-to-e-graph rewrite rules including verified empirical laws from Waves Z1–Z9, Y5–Y8, X3–X7, and E1–E4, and bottom-up minimal-cost AST extraction), exporting standard `.egg` sources.
  5. **`onix_egglog`:** Clean, reusable public library module (`EgglogSession`, `DatalogEngine`, `EGraph`, `CostModel`, congruence-closure saturation, formal equivalence proving, and minimal e-class diff helpers `diff_eclasses`) so sibling `OnixResearch` labs can consume one canonical zero-dependency pure-Rust Egglog core.
  6. **CLI (`research-lab reconcile`):** Strictly read-only over sibling repos and Mneme vaults, refuses to overwrite existing output directories, enforces zero host-local paths in outputs, and writes `RECONCILIATION_AND_HYPOTHESES.json`, `HYPOTHESES.md`, `datalog_facts.dl`, `egglog_rules.egg`, optional Cairn hypothesis proposals, and `COMPLETE` (published strictly last).

## Quick Start

```bash
cargo test
cargo run --release -- reconcile \
  --rsi-lab /path/to/rsi-lab \
  --onix-root /path/to/OnixResearch \
  --mneme-vault /path/to/rsi-lab-mneme \
  --out runs/reconcile-sample
```

Optional read-only live Mneme vault, pre-captured snapshot, or hermetic offline flags:
- `--mneme-vault <DIR>` (alias `--mneme-workspace <DIR>`: invokes read-only `mneme` CLI `workspace status/snapshot`, `memory beliefs/conflicts/corroboration`, and `document extract`; degrades gracefully if `mneme` is unavailable)
- `--mneme-scope <SCOPE>` / `--mneme-at <RFC3339>` (optional deterministic scope/timestamp overrides for Mneme belief & conflict views)
- `--offline` (explicit zero-dep hermetic offline mode skipping all external `mneme` CLI invocations)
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
- [Latest retained reconciliation evidence (`reconcile-20261128-sprint5`, live `mneme` CLI + 43 vault notes `00..42`)](evidence/reconcile-20261128-sprint5/HYPOTHESES.md)
- [Sprint 2 retained reconciliation evidence (`reconcile-20261128-sprint2`, live `mneme` CLI + 36 vault notes)](evidence/reconcile-20261128-sprint2/HYPOTHESES.md)
- [Historical retained reconciliation evidence (`reconcile-20261128`, live `mneme` CLI + 29 vault notes)](evidence/reconcile-20261128/HYPOTHESES.md)
- [Historical retained reconciliation evidence (`reconcile-20261127`)](evidence/reconcile-20261127/HYPOTHESES.md)

Generated runs belong in ignored `runs/`; compact reviewed records belong in `evidence/`. New research lanes and hypotheses use Cairn under `.cairn/`.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
