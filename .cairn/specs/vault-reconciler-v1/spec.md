# Vault Reconciler v1 Specification

## Purpose

Defines the `vault-reconciler-v1` capability for `OnixResearch/research-lab`: deterministic cross-vault ingestion, semi-naive Datalog reconciliation with stratified negation, Egglog-style e-graph equality saturation for hybrid architecture discovery, and Cairn hypothesis proposal emission.

## Requirements

### Requirement: Pure-Rust zero-dependency safety boundary
r[research.vault_reconciler.safety] The `research-lab` crate MUST forbid unsafe code (`#![forbid(unsafe_code)]`), MUST declare zero external crate dependencies in `Cargo.toml`, and MUST remain strictly read-only over all inspected sibling repositories and Mneme workspaces.

#### Scenario: Offline build and lint succeed
r[research.vault_reconciler.safety.offline]
- GIVEN the `research-lab` repository with no external crates fetched
- WHEN `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` run
- THEN compilation, lints, and all unit and integration tests pass with zero warnings

#### Scenario: Sibling inputs remain unmodified
r[research.vault_reconciler.safety.readonly]
- GIVEN caller-supplied `--rsi-lab`, `--onix-root`, and optional `--mneme-workspace` directories
- WHEN `research-lab reconcile` runs
- THEN zero files inside any input repository or workspace are created, modified, or deleted

### Requirement: Deterministic multi-vault ingestion with explicit evidence classes
r[research.vault_reconciler.ingest] The ingestion layer MUST deterministically parse committed `rsi-lab/docs/vault/*.adoc` notes, retained sibling-lab evidence summaries (`environment-lab`, `inference-lab`, `data-lab`, `memory-lab`, `systems-lab`, `campaign`), optional live `mneme` workspace metadata, and explicitly tagged org repo capability catalog entries, preserving strict separation between `vault_note`, `measured_evidence`, `mneme_workspace`, `local_repo_inspection`, and `org_repo_capability_catalog` evidence classes.

#### Scenario: Offline graceful degradation
r[research.vault_reconciler.ingest.offline_mneme]
- GIVEN no `--mneme-workspace` or an unavailable `mneme` binary
- WHEN `research-lab reconcile` runs
- THEN ingestion records `mneme_mode = "offline_committed_vault"` without failing and ingests all committed `rsi-lab/docs/vault/*.adoc` files deterministically

#### Scenario: Zero host-local path leakage
r[research.vault_reconciler.ingest.no_host_paths]
- GIVEN absolute filesystem paths passed via CLI flags (`--rsi-lab`, `--onix-root`, `--mneme-workspace`, `--out`)
- WHEN reconciliation artifacts are serialized
- THEN every emitted JSON, Markdown, `.dl`, `.egg`, and Cairn proposal file contains zero host-local path prefixes (`/home/`, `/Users/`, `/root/`, `/nix/store/`)

### Requirement: Semi-naive Datalog fixed-point reconciliation with stratified negation
r[research.vault_reconciler.datalog] The Datalog engine MUST compute exact minimal models using semi-naive fixed-point iteration over stratified rule layers, reject unstratifiable negative recursion cycles with a typed error, and derive `retracted_transitive`, `superseded_transitive`, `active_claim`, `contradiction_pair`, `resolved_supersession`, `stale_belief`, `failure_bridge`, and `novel_hypothesis`.

#### Scenario: Transitive retraction blocks downstream beliefs
r[research.vault_reconciler.datalog.retraction]
- GIVEN a dependency chain `D -> C -> B -> A` where `retracted(A)` holds
- WHEN semi-naive fixpoint evaluation completes
- THEN `retracted_transitive(D, A)` holds, `D` is excluded from `active_claim`, and `stale_belief` flags non-superseded dependents

#### Scenario: Negative recursion cycle fails closed
r[research.vault_reconciler.datalog.stratification]
- GIVEN a rule set containing a cyclic negative dependency (`p(X) :- q(X), !p(X)`)
- WHEN stratification runs
- THEN evaluation returns `Err(StratificationError)` before computing any model

#### Scenario: Semi-naive matches naive reference model
r[research.vault_reconciler.datalog.parity]
- GIVEN any valid stratified rule set and EDB fact base
- WHEN evaluated with semi-naive delta iteration and with naive full-relation iteration
- THEN both evaluators produce identical relation sets

### Requirement: Egglog-style e-graph equality saturation and cost extraction
r[research.vault_reconciler.egraph] The e-graph engine MUST maintain hash-consed e-nodes, union-find e-classes, full congruence-closure `rebuild`, bounded rewrite saturation with Datalog-to-e-graph bridge rules, and deterministic bottom-up minimal-cost AST extraction.

#### Scenario: Congruence closure merges equivalent parents
r[research.vault_reconciler.egraph.congruence]
- GIVEN terms `f(a)` and `f(b)` inserted into the e-graph
- WHEN `a` and `b` are unioned and `rebuild` runs
- THEN `find(f(a)) == find(f(b))`

#### Scenario: Minimal-cost hybrid architecture extraction
r[research.vault_reconciler.egraph.extract]
- GIVEN composite Onix RSI architecture terms and verified fusion rewrite rules
- WHEN bounded equality saturation and cost extraction run
- THEN the extractor returns deterministic lower-cost canonical hybrid terms and exports valid `.egg` rules

### Requirement: Atomic publication discipline and Cairn proposal handoff
r[research.vault_reconciler.publish] Every reconciliation run MUST write to a brand-new caller-selected output directory (refusing to overwrite an existing non-empty directory), emit `RECONCILIATION_AND_HYPOTHESES.json`, `HYPOTHESES.md`, `datalog_facts.dl`, and `egglog_rules.egg`, and write `COMPLETE` strictly last.

#### Scenario: Existing output directory is refused
r[research.vault_reconciler.publish.no_overwrite]
- GIVEN a target `--out` directory that already exists and is non-empty
- WHEN `research-lab reconcile` runs
- THEN the command exits with a non-zero error without modifying existing files

#### Scenario: Repeated runs are bit-identical
r[research.vault_reconciler.publish.determinism]
- GIVEN identical input snapshots
- WHEN `research-lab reconcile` runs twice into distinct output directories
- THEN every generated artifact produces an identical SHA-256 digest
