# Design — `hyp-capability-sandbox-systems-lab`

## Hypothesis Tuple

- `hypothesis_id`: `hyp-capability_sandbox-c5cef9e1`
- `capability_tag`: `capability_sandbox`
- `fail_lab`: `rsi-lab`
- `fail_mode`: `self_modifying_loop_sandbox_boundary`
- `mech_lab`: `systems-lab`
- `mechanism`: `protected_eval_isolation_boundary`
- `evidence_class`: `measured_evidence`
- `evidence_ref`: `systems-lab/evidence/batch2/manifest.json`

## Verification Protocol

1. Freeze fixture and pass/fail thresholds before execution (`0.0` existing-campaign `alpha` spent).
2. Run matched paired baseline (`fail_mode` unmitigated) vs candidate (`mechanism` applied) on a zero-overlap evaluation pool.
3. Retain compact aggregate-only evidence with zero host-local paths and explicit negative controls.
