# Why

Autonomous cross-vault reconciliation (`vault-reconciler-v1`) identified an untested cross-lab failure bridge:

- **Observed failure mode:** `fixed_depth_horizon_collapse` in `rsi-lab`
- **Candidate cross-lab mechanism:** `bounded_sparse_quant_sys1_contract` from `inference-lab` (`evidence_class = measured_evidence`)
- **Provenance reference:** `inference-lab/evidence/batch9/inputs.json`
- **Egglog minimal-cost hybrid extraction:** `(sandboxed_rsi_loop rwkv7 bounded_exec)` (Egglog cost `131` -> `31`, saving `-100`)

# What Changes

- Specify a default-off, measure-first consumer experiment pairing `fixed_depth_horizon_collapse` with `bounded_sparse_quant_sys1_contract`.
- Gate adoption strictly on an independent blind lockbox or contract verification harness in `rsi-lab` / `inference-lab` with zero regression on existing verified baselines.

# Non-Claim

This Cairn proposal is a generated research hypothesis (`priority_score = 160`). No sibling repository code, production bundle, or campaign ledger has been mutated.
