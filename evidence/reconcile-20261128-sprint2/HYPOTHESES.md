# Cross-Vault Reconciliation & Hypothesis Discovery Report

- **Engine:** `OnixResearch/research-lab` (`vault-reconciler-v1`, `#![forbid(unsafe_code)]`, zero external crates)
- **Mneme mode:** `live_mneme_cli_bridge` (live CLI active: `true`) — revision `bf51a08f0bf3422b211e31208da84208`, `72` committed records
- **Live Mneme CLI (`mneme-core` / `mneme-memory` / `mneme-datalog`):** `0` beliefs, `0` conflicts, `0` corroborations, `36` document extracts (`292` revision-pinned candidates) via `[mneme workspace status, mneme workspace snapshot, mneme memory beliefs, mneme memory conflicts, mneme document extract]`
- **Ingested corpus:** `36` `rsi-lab` vault `.adoc` notes, `89` sibling-lab evidence / repo records
- **Datalog fixpoint:** `455` EDB facts -> `200` IDB facts derived (`655` total across `2` strata in `7` iterations, `26` rule firings)
- **Egglog saturation:** `86` e-classes, `119` e-nodes, `4` iterations (clean fixpoint: `true`), `33` unions

> **Protocol Non-Claim:** Entries tagged `org_repo_capability_catalog` or `local_repo_inspection` are unmeasured capability bridges, strictly distinct from `measured_evidence` and `vault_note` receipts.

## 0. Provenance Separation (Live Mneme CLI vs. Cross-Repo Reconciliation vs. Egglog Saturation)

| Layer | Engine / Source | Owned Outputs in This Run |
| --- | --- | --- |
| **Native Mneme Backend** | `mneme_native_cli` (`mneme-core` / `mneme-memory` / `mneme-datalog`) | `live_cli_active=true`, `72` committed records, `0` native beliefs, `0` native conflicts, `0` corroborations, `292` document extraction candidates |
| **Cross-Repo Reconciliation** | `research_lab_cross_repo_datalog` (`rsi-lab` + sibling Onix repos) | `62` active claims, `2` cross-repo contradictions, `2` resolved supersessions, `53` failure bridges, `53` novel hypotheses |
| **Architecture Saturation** | `research_lab_egglog_egraph` (Egglog e-graph + Cairn proposals) | `86` e-classes, `119` e-nodes, `16` minimal-cost extracted hybrid architectures |

## 1. Datalog Reconciliation Findings

### Active Cross-Lab Contradictions (`2`)

| Topic | Claim A (Positive) | Verdict A | Claim B (Negative) | Verdict B |
| --- | --- | --- | --- | --- |
| `beyond_rules_r1_split_hygiene` | `rsi_beyond_rules_gen2_advance` | `ADVANCE` | `datalab_split_audit_non_crypto_blocker` | `OPEN_NO_GO_BLOCKER_NON_CRYPTO_SPLIT_AUDIT` |
| `fast_weight_in_place_retraction_safety` | `rsi_fast_weight_plasticity_gain` | `FAST_WEIGHT_PLASTICITY_OBSERVED` | `memlab_fast_weight_retraction_collateral` | `IN_PLACE_FAST_WEIGHT_RETRACTION_COLLATERAL_DAMAGE` |

### Resolved Temporal Supersessions (`2`)

| Topic | Superseded Claim | Old Verdict | Active Replacement | New Verdict |
| --- | --- | --- | --- | --- |
| `continual_multitask_r2_packaging_hygiene` | `rsi_wave_v_bundle_hygiene_hold` | `HOLD_FOR_BUNDLE_HYGIENE_AND_SEALED_RUNTIME_EVAL` | `rsi_wave_x2_bundle_hygiene_pass` | `PASS_P1_PACKAGING_HYGIENE_RESOLVED` |
| `modular_expert_composition_stability` | `rsi_wave_y6_norm_imbalance_and_gate_drift` | `MIXED_OR_NEUTRAL_RESULTS_RECORDED` | `rsi_wave_y6v3_prompt_locked_super_pareto` | `TRACK_A_PROMPT_LOCKED_ROUTED_HEAD_UNIFIED_WIN_AND_TRACK_B_ACCELERATED_PARETO` |

### Transitive Retractions (`9`) & Stale Beliefs (`4`)

| Stale Claim | Lab | Topic | Retracted/Superseded Root | Evidence Ref |
| --- | --- | --- | --- | --- |
| `legacy_harbor_shape_r13_projection` | `rsi-lab` | `harbor_shape_policy_line` | `harbor_shape_policy_line` | `rsi-lab/docs/vault/00-rsi-lab-overview.adoc` |
| `legacy_harbor_shape_r13_projection` | `rsi-lab` | `harbor_shape_policy_line` | `harbor_shape_policy_line` | `rsi-lab/docs/vault/01-wave-e-f-g-stacked-pure-binary-rsi.adoc` |
| `legacy_harbor_shape_r13_projection` | `rsi-lab` | `harbor_shape_policy_line` | `harbor_shape_policy_line` | `rsi-lab/docs/vault/02-pure-rust-migration-and-cuda-engine.adoc` |
| `rsi_pre_x2_release_readiness_note` | `rsi-lab` | `continual_multitask_r2_release_readiness` | `rsi_wave_v_bundle_hygiene_hold` | `rsi-lab/docs/vault/21-wave-v-test-time-program-synthesis-and-sealed-audit.adoc` |

## 2. Egglog Minimal-Cost Extracted Hybrid Architectures

| Rank | Candidate | Initial Cost | Extracted Cost | Saving | Extracted Canonical Term |
| ---: | --- | ---: | ---: | ---: | --- |
| 1 | `arch-16-tri-pillar-telepathic-modular-super-pareto` | 290 | 38 | -252 | `(tri_pillar_autonomous_rsi_stack prompt_locked_routed_head k4_soft_thought_telepathy cross_model_dual_dsl)` |
| 2 | `arch-03-verified-growing-rwkv7-blind` | 178 | 55 | -123 | `(blind_certified (verified_growing_rwkv7 noble zero_init) falsifier_swarm)` |
| 3 | `arch-04-sandboxed-fused-sssm-bt` | 131 | 31 | -100 | `(sandboxed_rsi_loop rwkv7 bounded_exec)` |
| 4 | `arch-01-retractable-sssm-bt-fabric` | 126 | 35 | -91 | `(fabric_retractable_swarm delta_s fabric_delta_s)` |
| 5 | `arch-13-prompt-locked-super-pareto-hybrid` | 109 | 29 | -80 | `(super_pareto_hybrid_rwkv7_qwen3 prompt_locked_routed_head qwen3_8b_check_escalation)` |
| 6 | `arch-05-formally-verified-rust-dsl-vm` | 110 | 52 | -58 | `(blind_certified (formally_verified_skill_vm rust_dsl aeneas) falsifier_swarm)` |
| 7 | `arch-08-typed-steel-ucan-bridge` | 130 | 75 | -55 | `(blind_certified (typed_steel_bridge sexpr kamacite_basalt) falsifier_swarm)` |
| 8 | `arch-15-cross-model-blind-zero-check-consensus` | 102 | 48 | -54 | `(blind_certified (cross_model_zero_check_consensus model_a_rust_dsl model_b_py_dsl) falsifier_swarm)` |
| 9 | `arch-14-multihop-trained-latent-telepathy` | 78 | 26 | -52 | `(trained_multihop_latent_telepathy k4_soft_thought_telepathy multihop_filler_invariant)` |
| 10 | `arch-07-valence-attested-campaign-frontier` | 101 | 49 | -52 | `(blind_certified (valence_attested_frontier campaign_core valence) falsifier_swarm)` |
| 11 | `arch-02-quarantined-sleep-skill-loop` | 132 | 80 | -52 | `(compose (skill_vm rust_dsl) (quarantined_sleep_lora dev_traces data_lab_sha256))` |
| 12 | `arch-10-nullspace-sleep-routed-expert` | 74 | 30 | -44 | `(zero_regression_sleep_consolidated routed_sparse_expert nullspace_lm_head)` |
| 13 | `arch-06-seam-refactored-rust-dsl-sleep` | 142 | 99 | -43 | `(compose (sleep_consolidate dev_traces lora) (seam_refactored_skill_vm rust_dsl vein))` |
| 14 | `arch-11-frozen-rwkv7-discrete-swarm-comms` | 74 | 37 | -37 | `(frozen_backbone_comms rwkv7 compact_discrete_program_or_text)` |
| 15 | `arch-09-zero-drift-grow-rwkv7-24l-to-26l` | 54 | 25 | -29 | `(exact_zero_drift_grown_26l rwkv7_26l_plus_6p94pct birth_drift_zero)` |
| 16 | `arch-12-zero-check-symmetric-dual-dsl-repair` | 56 | 27 | -29 | `(counterexample_repaired_consensus_100pct rust_dsl python_subset_dsl)` |

## 3. Top Ranked Cross-Lab Novel Hypotheses (`53` Total)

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
| 11 | `hyp-state_exchange-84b50028` | 160 | `measured_evidence` | `rsi-lab:post_hoc_bilinear_bridge_ood_entity_overfit` | `systems-lab:saga_recovery_and_rlm_offloading` | `systems-lab/evidence/batch4/manifest.json` |
| 12 | `hyp-retractable_state-13c0304e` | 160 | `measured_evidence` | `rsi-lab:r2b_in_place_weight_overwrite` | `memory-lab:bfo_snap_span_non_gating_abduction` | `memory-lab/evidence/neurowl-bfo-abduction-comparison/manifest.json` |
| 13 | `hyp-retractable_state-9e8d0e02` | 160 | `measured_evidence` | `rsi-lab:r2b_in_place_weight_overwrite` | `memory-lab:bitemporal_valid_time_supersession` | `memory-lab/evidence/bitemporal-valid-time-revision/manifest.json` |
| 14 | `hyp-retractable_state-28a90920` | 160 | `measured_evidence` | `rsi-lab:r2b_in_place_weight_overwrite` | `memory-lab:cls_hybrid_retractable_memory` | `memory-lab/evidence/fast-weight-vs-retractable/manifest.json` |
| 15 | `hyp-retractable_state-bb599241` | 160 | `measured_evidence` | `rsi-lab:r2b_in_place_weight_overwrite` | `memory-lab:snapshot_rollback_lineage_retraction` | `memory-lab/evidence/memt-latent-state-comparison/manifest.json` |
| 16 | `hyp-capability_sandbox-c5cef9e1` | 160 | `measured_evidence` | `rsi-lab:self_modifying_loop_sandbox_boundary` | `systems-lab:protected_eval_isolation_boundary` | `systems-lab/evidence/batch2/manifest.json` |
| 17 | `hyp-retractable_state-d5b55ac7` | 160 | `measured_evidence` | `rsi-lab:ungated_recurrent_state_prefix_retention_bleed` | `memory-lab:bfo_snap_span_non_gating_abduction` | `memory-lab/evidence/neurowl-bfo-abduction-comparison/manifest.json` |
| 18 | `hyp-retractable_state-dc2c08e9` | 160 | `measured_evidence` | `rsi-lab:ungated_recurrent_state_prefix_retention_bleed` | `memory-lab:bitemporal_valid_time_supersession` | `memory-lab/evidence/bitemporal-valid-time-revision/manifest.json` |
| 19 | `hyp-retractable_state-9a5b2017` | 160 | `measured_evidence` | `rsi-lab:ungated_recurrent_state_prefix_retention_bleed` | `memory-lab:cls_hybrid_retractable_memory` | `memory-lab/evidence/fast-weight-vs-retractable/manifest.json` |
| 20 | `hyp-retractable_state-5dbe6e54` | 160 | `measured_evidence` | `rsi-lab:ungated_recurrent_state_prefix_retention_bleed` | `memory-lab:snapshot_rollback_lineage_retraction` | `memory-lab/evidence/memt-latent-state-comparison/manifest.json` |

