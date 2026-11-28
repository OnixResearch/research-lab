# Design — `hyp-retractable-state-memory-lab`

## Hypothesis Tuple

- `hypothesis_id`: `hyp-retractable_state-348573d8`
- `capability_tag`: `retractable_state`
- `fail_lab`: `rsi-lab`
- `fail_mode`: `collateral_solo_flips_on_update`
- `mech_lab`: `memory-lab`
- `mechanism`: `bfo_snap_span_non_gating_abduction`
- `evidence_class`: `measured_evidence`
- `evidence_ref`: `memory-lab/evidence/neurowl-bfo-abduction-comparison/manifest.json`

## Verification Protocol

1. Freeze fixture and pass/fail thresholds before execution (`0.0` existing-campaign `alpha` spent).
2. Run matched paired baseline (`fail_mode` unmitigated) vs candidate (`mechanism` applied) on a zero-overlap evaluation pool.
3. Retain compact aggregate-only evidence with zero host-local paths and explicit negative controls.
