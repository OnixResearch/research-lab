# Why

Autonomous cross-vault reconciliation (`vault-reconciler-v1`) identified an untested cross-lab failure bridge:

- **Observed failure mode:** `unguarded_skill_schema_collision` in `rsi-lab`
- **Candidate cross-lab mechanism:** `functorial_schema_migration_cohorts` from `data-lab` (`evidence_class = measured_evidence`)
- **Provenance reference:** `data-lab/evidence/ontoaxiom-cohort-and-functorial-migration/manifest.json`
- **Egglog minimal-cost hybrid extraction:** `(compose (sleep_consolidate dev_traces lora) (seam_refactored_skill_vm rust_dsl vein))` (Egglog cost `142` -> `99`, saving `-43`)

# What Changes

- Specify a default-off, measure-first consumer experiment pairing `unguarded_skill_schema_collision` with `functorial_schema_migration_cohorts`.
- Gate adoption strictly on an independent blind lockbox or contract verification harness in `rsi-lab` / `data-lab` with zero regression on existing verified baselines.

# Non-Claim

This Cairn proposal is a generated research hypothesis (`priority_score = 143`). No sibling repository code, production bundle, or campaign ledger has been mutated.
