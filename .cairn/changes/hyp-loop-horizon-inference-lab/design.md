# Design — `hyp-loop-horizon-inference-lab`

## Hypothesis Tuple

- `hypothesis_id`: `hyp-loop_horizon-987bef97`
- `capability_tag`: `loop_horizon`
- `fail_lab`: `rsi-lab`
- `fail_mode`: `fixed_depth_horizon_collapse`
- `mech_lab`: `inference-lab`
- `mechanism`: `bounded_sparse_quant_sys1_contract`
- `evidence_class`: `measured_evidence`
- `evidence_ref`: `inference-lab/evidence/batch9/inputs.json`

## Verification Protocol

1. Freeze fixture and pass/fail thresholds before execution (`0.0` existing-campaign `alpha` spent).
2. Run matched paired baseline (`fail_mode` unmitigated) vs candidate (`mechanism` applied) on a zero-overlap evaluation pool.
3. Retain compact aggregate-only evidence with zero host-local paths and explicit negative controls.
