# Design — `hyp-split-quarantine-data-lab`

## Hypothesis Tuple

- `hypothesis_id`: `hyp-split_quarantine-b9e3ddb8`
- `capability_tag`: `split_quarantine`
- `fail_lab`: `rsi-lab`
- `fail_mode`: `naive_sft_plasticity_damage`
- `mech_lab`: `data-lab`
- `mechanism`: `transitive_split_quarantine_audit`
- `evidence_class`: `measured_evidence`
- `evidence_ref`: `data-lab/evidence/rsi-split-quarantine-and-target-cohorts/manifest.json`

## Verification Protocol

1. Freeze fixture and pass/fail thresholds before execution (`0.0` existing-campaign `alpha` spent).
2. Run matched paired baseline (`fail_mode` unmitigated) vs candidate (`mechanism` applied) on a zero-overlap evaluation pool.
3. Retain compact aggregate-only evidence with zero host-local paths and explicit negative controls.
