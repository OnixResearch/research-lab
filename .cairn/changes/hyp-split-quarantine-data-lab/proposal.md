# Why

Autonomous cross-vault reconciliation (`vault-reconciler-v1`) identified an untested cross-lab failure bridge:

- **Observed failure mode:** `naive_sft_plasticity_damage` in `rsi-lab`
- **Candidate cross-lab mechanism:** `transitive_split_quarantine_audit` from `data-lab` (`evidence_class = measured_evidence`)
- **Provenance reference:** `data-lab/evidence/rsi-split-quarantine-and-target-cohorts/manifest.json`
- **Egglog minimal-cost hybrid extraction:** `(compose (skill_vm rust_dsl) (quarantined_sleep_lora dev_traces data_lab_sha256))` (Egglog cost `132` -> `80`, saving `-52`)

# What Changes

- Specify a default-off, measure-first consumer experiment pairing `naive_sft_plasticity_damage` with `transitive_split_quarantine_audit`.
- Gate adoption strictly on an independent blind lockbox or contract verification harness in `rsi-lab` / `data-lab` with zero regression on existing verified baselines.

# Non-Claim

This Cairn proposal is a generated research hypothesis (`priority_score = 152`). No sibling repository code, production bundle, or campaign ledger has been mutated.
