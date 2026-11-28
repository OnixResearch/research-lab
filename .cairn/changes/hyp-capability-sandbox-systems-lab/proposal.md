# Why

Autonomous cross-vault reconciliation (`vault-reconciler-v1`) identified an untested cross-lab failure bridge:

- **Observed failure mode:** `self_modifying_loop_sandbox_boundary` in `rsi-lab`
- **Candidate cross-lab mechanism:** `protected_eval_isolation_boundary` from `systems-lab` (`evidence_class = measured_evidence`)
- **Provenance reference:** `systems-lab/evidence/batch2/manifest.json`
- **Egglog minimal-cost hybrid extraction:** `(sandboxed_rsi_loop rwkv7 bounded_exec)` (Egglog cost `131` -> `31`, saving `-100`)

# What Changes

- Specify a default-off, measure-first consumer experiment pairing `self_modifying_loop_sandbox_boundary` with `protected_eval_isolation_boundary`.
- Gate adoption strictly on an independent blind lockbox or contract verification harness in `rsi-lab` / `systems-lab` with zero regression on existing verified baselines.

# Non-Claim

This Cairn proposal is a generated research hypothesis (`priority_score = 160`). No sibling repository code, production bundle, or campaign ledger has been mutated.
