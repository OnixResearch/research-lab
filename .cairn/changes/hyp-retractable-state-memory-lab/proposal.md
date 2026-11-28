# Why

Autonomous cross-vault reconciliation (`vault-reconciler-v1`) identified an untested cross-lab failure bridge:

- **Observed failure mode:** `collateral_solo_flips_on_update` in `rsi-lab`
- **Candidate cross-lab mechanism:** `bfo_snap_span_non_gating_abduction` from `memory-lab` (`evidence_class = measured_evidence`)
- **Provenance reference:** `memory-lab/evidence/neurowl-bfo-abduction-comparison/manifest.json`
- **Egglog minimal-cost hybrid extraction:** `(fabric_retractable_swarm delta_s fabric_delta_s)` (Egglog cost `126` -> `35`, saving `-91`)

# What Changes

- Specify a default-off, measure-first consumer experiment pairing `collateral_solo_flips_on_update` with `bfo_snap_span_non_gating_abduction`.
- Gate adoption strictly on an independent blind lockbox or contract verification harness in `rsi-lab` / `memory-lab` with zero regression on existing verified baselines.

# Non-Claim

This Cairn proposal is a generated research hypothesis (`priority_score = 160`). No sibling repository code, production bundle, or campaign ledger has been mutated.
