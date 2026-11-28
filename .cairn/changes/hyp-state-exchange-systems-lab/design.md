# Design — `hyp-state-exchange-systems-lab`

## Hypothesis Tuple

- `hypothesis_id`: `hyp-state_exchange-30f23d76`
- `capability_tag`: `state_exchange`
- `fail_lab`: `rsi-lab`
- `fail_mode`: `multi_spark_latent_state_sync_gap`
- `mech_lab`: `systems-lab`
- `mechanism`: `saga_recovery_and_rlm_offloading`
- `evidence_class`: `measured_evidence`
- `evidence_ref`: `systems-lab/evidence/batch4/manifest.json`

## Verification Protocol

1. Freeze fixture and pass/fail thresholds before execution (`0.0` existing-campaign `alpha` spent).
2. Run matched paired baseline (`fail_mode` unmitigated) vs candidate (`mechanism` applied) on a zero-overlap evaluation pool.
3. Retain compact aggregate-only evidence with zero host-local paths and explicit negative controls.
