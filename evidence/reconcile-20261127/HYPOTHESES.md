# Cross-Vault Reconciliation & Hypothesis Discovery Report

- **Engine:** `OnixResearch/research-lab` (`vault-reconciler-v1`, `#![forbid(unsafe_code)]`, zero external crates)
- **Mneme mode:** `precaptured_mneme_snapshot` (revision `ed110f43fa9869bfa0878edb57eeabf4`, `50` committed records)
- **Ingested corpus:** `25` `rsi-lab` vault `.adoc` notes, `88` sibling-lab evidence / repo records
- **Datalog fixpoint:** `259` EDB facts -> `146` IDB facts derived (`405` total across `2` strata in `7` iterations, `26` rule firings)
- **Egglog saturation:** `53` e-classes, `73` e-nodes, `3` iterations (clean fixpoint: `true`), `20` unions

> **Protocol Non-Claim:** Entries tagged `org_repo_capability_catalog` or `local_repo_inspection` are unmeasured capability bridges, strictly distinct from `measured_evidence` and `vault_note` receipts.

## 1. Datalog Reconciliation Findings

### Active Cross-Lab Contradictions (`2`)

| Topic | Claim A (Positive) | Verdict A | Claim B (Negative) | Verdict B |
| --- | --- | --- | --- | --- |
| `beyond_rules_r1_split_hygiene` | `rsi_beyond_rules_gen2_advance` | `ADVANCE` | `datalab_split_audit_non_crypto_blocker` | `OPEN_NO_GO_BLOCKER_NON_CRYPTO_SPLIT_AUDIT` |
| `fast_weight_in_place_retraction_safety` | `rsi_fast_weight_plasticity_gain` | `FAST_WEIGHT_PLASTICITY_OBSERVED` | `memlab_fast_weight_retraction_collateral` | `IN_PLACE_FAST_WEIGHT_RETRACTION_COLLATERAL_DAMAGE` |

### Resolved Temporal Supersessions (`1`)

| Topic | Superseded Claim | Old Verdict | Active Replacement | New Verdict |
| --- | --- | --- | --- | --- |
| `continual_multitask_r2_packaging_hygiene` | `rsi_wave_v_bundle_hygiene_hold` | `HOLD_FOR_BUNDLE_HYGIENE_AND_SEALED_RUNTIME_EVAL` | `rsi_wave_x2_bundle_hygiene_pass` | `PASS_P1_PACKAGING_HYGIENE_RESOLVED` |

### Transitive Retractions (`6`) & Stale Beliefs (`4`)

| Stale Claim | Lab | Topic | Retracted/Superseded Root | Evidence Ref |
| --- | --- | --- | --- | --- |
| `legacy_harbor_shape_r13_projection` | `rsi-lab` | `harbor_shape_policy_line` | `harbor_shape_policy_line` | `rsi-lab/docs/vault/00-rsi-lab-overview.adoc` |
| `legacy_harbor_shape_r13_projection` | `rsi-lab` | `harbor_shape_policy_line` | `harbor_shape_policy_line` | `rsi-lab/docs/vault/01-wave-e-f-g-stacked-pure-binary-rsi.adoc` |
| `legacy_harbor_shape_r13_projection` | `rsi-lab` | `harbor_shape_policy_line` | `harbor_shape_policy_line` | `rsi-lab/docs/vault/02-pure-rust-migration-and-cuda-engine.adoc` |
| `rsi_pre_x2_release_readiness_note` | `rsi-lab` | `continual_multitask_r2_release_readiness` | `rsi_wave_v_bundle_hygiene_hold` | `rsi-lab/docs/vault/21-wave-v-test-time-program-synthesis-and-sealed-audit.adoc` |

## 2. Egglog Minimal-Cost Extracted Hybrid Architectures

| Rank | Candidate | Initial Cost | Extracted Cost | Saving | Extracted Canonical Term |
| ---: | --- | ---: | ---: | ---: | --- |
| 1 | `arch-03-verified-growing-rwkv7-blind` | 178 | 55 | -123 | `(blind_certified (verified_growing_rwkv7 noble zero_init) falsifier_swarm)` |
| 2 | `arch-04-sandboxed-fused-sssm-bt` | 131 | 31 | -100 | `(sandboxed_rsi_loop rwkv7 bounded_exec)` |
| 3 | `arch-01-retractable-sssm-bt-fabric` | 126 | 35 | -91 | `(fabric_retractable_swarm delta_s fabric_delta_s)` |
| 4 | `arch-05-formally-verified-rust-dsl-vm` | 110 | 52 | -58 | `(blind_certified (formally_verified_skill_vm rust_dsl aeneas) falsifier_swarm)` |
| 5 | `arch-08-typed-steel-ucan-bridge` | 130 | 75 | -55 | `(blind_certified (typed_steel_bridge sexpr kamacite_basalt) falsifier_swarm)` |
| 6 | `arch-07-valence-attested-campaign-frontier` | 101 | 49 | -52 | `(blind_certified (valence_attested_frontier campaign_core valence) falsifier_swarm)` |
| 7 | `arch-02-quarantined-sleep-skill-loop` | 132 | 80 | -52 | `(compose (skill_vm rust_dsl) (quarantined_sleep_lora dev_traces data_lab_sha256))` |
| 8 | `arch-06-seam-refactored-rust-dsl-sleep` | 142 | 99 | -43 | `(compose (sleep_consolidate dev_traces lora) (seam_refactored_skill_vm rust_dsl vein))` |

## 3. Top Ranked Cross-Lab Novel Hypotheses (`43` Total)

| Rank | Hypothesis ID | Score | Evidence Class | Failure (`Lab:Mode`) | Bridged Mechanism (`Lab:Mech`) | Provenance Ref |
| ---: | --- | ---: | --- | --- | --- | --- |
| 1 | `hyp-retractable_state-348573d8` | 160 | `measured_evidence` | `rsi-lab:collateral_solo_flips_on_update` | `memory-lab:bfo_snap_span_non_gating_abduction` | `memory-lab/evidence/neurowl-bfo-abduction-comparison/manifest.json` |
| 2 | `hyp-retractable_state-b76dcc2b` | 160 | `measured_evidence` | `rsi-lab:collateral_solo_flips_on_update` | `memory-lab:bitemporal_valid_time_supersession` | `memory-lab/evidence/bitemporal-valid-time-revision/manifest.json` |
| 3 | `hyp-retractable_state-6b4297e2` | 160 | `measured_evidence` | `rsi-lab:collateral_solo_flips_on_update` | `memory-lab:cls_hybrid_retractable_memory` | `memory-lab/evidence/fast-weight-vs-retractable/manifest.json` |
| 4 | `hyp-retractable_state-c83f16ad` | 160 | `measured_evidence` | `rsi-lab:collateral_solo_flips_on_update` | `memory-lab:snapshot_rollback_lineage_retraction` | `memory-lab/evidence/memt-latent-state-comparison/manifest.json` |
| 5 | `hyp-retractable_state-5e5ce090` | 160 | `measured_evidence` | `rsi-lab:fast_weight_in_place_retraction_leak` | `memory-lab:bfo_snap_span_non_gating_abduction` | `memory-lab/evidence/neurowl-bfo-abduction-comparison/manifest.json` |
| 6 | `hyp-retractable_state-04bff572` | 160 | `measured_evidence` | `rsi-lab:fast_weight_in_place_retraction_leak` | `memory-lab:bitemporal_valid_time_supersession` | `memory-lab/evidence/bitemporal-valid-time-revision/manifest.json` |
| 7 | `hyp-retractable_state-3982eec1` | 160 | `measured_evidence` | `rsi-lab:fast_weight_in_place_retraction_leak` | `memory-lab:cls_hybrid_retractable_memory` | `memory-lab/evidence/fast-weight-vs-retractable/manifest.json` |
| 8 | `hyp-retractable_state-ba6924ab` | 160 | `measured_evidence` | `rsi-lab:fast_weight_in_place_retraction_leak` | `memory-lab:snapshot_rollback_lineage_retraction` | `memory-lab/evidence/memt-latent-state-comparison/manifest.json` |
| 9 | `hyp-loop_horizon-987bef97` | 160 | `measured_evidence` | `rsi-lab:fixed_depth_horizon_collapse` | `inference-lab:bounded_sparse_quant_sys1_contract` | `inference-lab/evidence/batch9/inputs.json` |
| 10 | `hyp-state_exchange-30f23d76` | 160 | `measured_evidence` | `rsi-lab:multi_spark_latent_state_sync_gap` | `systems-lab:saga_recovery_and_rlm_offloading` | `systems-lab/evidence/batch4/manifest.json` |
| 11 | `hyp-retractable_state-13c0304e` | 160 | `measured_evidence` | `rsi-lab:r2b_in_place_weight_overwrite` | `memory-lab:bfo_snap_span_non_gating_abduction` | `memory-lab/evidence/neurowl-bfo-abduction-comparison/manifest.json` |
| 12 | `hyp-retractable_state-9e8d0e02` | 160 | `measured_evidence` | `rsi-lab:r2b_in_place_weight_overwrite` | `memory-lab:bitemporal_valid_time_supersession` | `memory-lab/evidence/bitemporal-valid-time-revision/manifest.json` |
| 13 | `hyp-retractable_state-28a90920` | 160 | `measured_evidence` | `rsi-lab:r2b_in_place_weight_overwrite` | `memory-lab:cls_hybrid_retractable_memory` | `memory-lab/evidence/fast-weight-vs-retractable/manifest.json` |
| 14 | `hyp-retractable_state-bb599241` | 160 | `measured_evidence` | `rsi-lab:r2b_in_place_weight_overwrite` | `memory-lab:snapshot_rollback_lineage_retraction` | `memory-lab/evidence/memt-latent-state-comparison/manifest.json` |
| 15 | `hyp-capability_sandbox-c5cef9e1` | 160 | `measured_evidence` | `rsi-lab:self_modifying_loop_sandbox_boundary` | `systems-lab:protected_eval_isolation_boundary` | `systems-lab/evidence/batch2/manifest.json` |
| 16 | `hyp-split_quarantine-b9e3ddb8` | 152 | `measured_evidence` | `rsi-lab:naive_sft_plasticity_damage` | `data-lab:transitive_split_quarantine_audit` | `data-lab/evidence/rsi-split-quarantine-and-target-cohorts/manifest.json` |
| 17 | `hyp-structural_refactoring-38d65a64` | 143 | `measured_evidence` | `rsi-lab:unguarded_skill_schema_collision` | `data-lab:functorial_schema_migration_cohorts` | `data-lab/evidence/ontoaxiom-cohort-and-functorial-migration/manifest.json` |
| 18 | `hyp-formal_verification-e9000740` | 130 | `local_repo_inspection` | `rsi-lab:bytecode_self_assign_register_clobber` | `trace-lab:trace_lab_dive_tla_checker` | `trace-lab/README.md` |
| 19 | `hyp-formal_verification-c0886ed9` | 130 | `local_repo_inspection` | `rsi-lab:unguarded_skill_schema_collision` | `trace-lab:trace_lab_dive_tla_checker` | `trace-lab/README.md` |
| 20 | `hyp-typed_interchange-3b7a7cc4` | 125 | `local_repo_inspection` | `rsi-lab:linear_rnn_sexpr_paren_depth_collapse` | `basalt:basalt_ucan_steel_dto_boundary` | `basalt/README.md` |

