# Cross-Vault Reconciliation & Hypothesis Discovery Report

- **Engine:** `OnixResearch/research-lab` (`vault-reconciler-v1`, `#![forbid(unsafe_code)]`, zero external crates)
- **Mneme mode:** `live_mneme_cli_bridge` (live CLI active: `true`) — revision `51de60f1fb6ecd1c1c92da2244251d90`, `104` committed records
- **Live Mneme CLI (`mneme-core` / `mneme-memory` / `mneme-datalog`):** `0` beliefs, `0` conflicts, `0` corroborations, `52` document extracts (`369` revision-pinned candidates) via `[mneme workspace status, mneme workspace snapshot, mneme memory beliefs, mneme memory conflicts, mneme document extract]`
- **Ingested corpus:** `51` `rsi-lab` vault `.adoc` notes, `105` sibling-lab evidence / repo records
- **Datalog fixpoint:** `693` EDB facts -> `432` IDB facts derived (`1125` total across `2` strata in `7` iterations, `26` rule firings)
- **Egglog saturation:** `136` e-classes, `191` e-nodes, `4` iterations (clean fixpoint: `true`), `55` unions

> **Protocol Non-Claim:** Entries tagged `org_repo_capability_catalog` or `local_repo_inspection` are unmeasured capability bridges, strictly distinct from `measured_evidence` and `vault_note` receipts.

## 0. Provenance Separation (Live Mneme CLI vs. Cross-Repo Reconciliation vs. Egglog Saturation)

| Layer | Engine / Source | Owned Outputs in This Run |
| --- | --- | --- |
| **Native Mneme Backend** | `mneme_native_cli` (`mneme-core` / `mneme-memory` / `mneme-datalog`) | `live_cli_active=true`, `104` committed records, `0` native beliefs, `0` native conflicts, `0` corroborations, `369` document extraction candidates |
| **Cross-Repo Reconciliation** | `research_lab_cross_repo_datalog` (`rsi-lab` + sibling Onix repos) | `102` active claims, `2` cross-repo contradictions, `10` resolved supersessions, `127` failure bridges, `127` novel hypotheses |
| **Architecture Saturation** | `research_lab_egglog_egraph` (Egglog e-graph + Cairn proposals) | `136` e-classes, `191` e-nodes, `28` minimal-cost extracted hybrid architectures |

## 1. Datalog Reconciliation Findings

### Active Cross-Lab Contradictions (`2`)

| Topic | Claim A (Positive) | Verdict A | Claim B (Negative) | Verdict B |
| --- | --- | --- | --- | --- |
| `beyond_rules_r1_split_hygiene` | `rsi_beyond_rules_gen2_advance` | `ADVANCE` | `datalab_split_audit_non_crypto_blocker` | `OPEN_NO_GO_BLOCKER_NON_CRYPTO_SPLIT_AUDIT` |
| `fast_weight_in_place_retraction_safety` | `rsi_fast_weight_plasticity_gain` | `FAST_WEIGHT_PLASTICITY_OBSERVED` | `memlab_fast_weight_retraction_collateral` | `IN_PLACE_FAST_WEIGHT_RETRACTION_COLLATERAL_DAMAGE` |

### Resolved Temporal Supersessions (`10`)

| Topic | Superseded Claim | Old Verdict | Active Replacement | New Verdict |
| --- | --- | --- | --- | --- |
| `arch16_quad_pillar_unification` | `rsi_wave_y8_utility_topk_and_arch16_pilot` | `WAVE_Y8_MIXED_OR_NEGATIVE_RECORDED` | `rsi_wave_z9_arch16_quad_pillar_verified` | `ADVANCE_ARCH16_QUAD_PILLAR_VERIFIED` |
| `continual_multitask_r2_packaging_hygiene` | `rsi_wave_v_bundle_hygiene_hold` | `HOLD_FOR_BUNDLE_HYGIENE_AND_SEALED_RUNTIME_EVAL` | `rsi_wave_x2_bundle_hygiene_pass` | `PASS_P1_PACKAGING_HYGIENE_RESOLVED` |
| `direct_zero_prior_noble_synthesis` | `rsi_wave_n1_noble_zero_prior_direct_synth_0_of_60` | `ZERO_PRIOR_NOBLE_0_OF_60_STATIC_SHIELD_91_100PCT` | `rsi_wave_n2_certified_rust_to_noble_lowering_91p7pct` | `RUST_TO_NOBLE_LOWERING_33_OF_36_91P7PCT_100PCT_CERTIFIED` |
| `egglog_multiform_sleep_consolidation` | `rsi_wave_e2_full_paren_sleep_mismatch` | `FULL_PAREN_PRINTER_NLL_MISMATCH_11_OF_36_VS_20_OF_36_BASE` | `rsi_wave_e3_precedence_egglog_sleep_34_of_36` | `PRECEDENCE_EGGLOG_M3_SLEEP_PLUS_38P9PP_34_OF_36_VERIFIED` |
| `modular_expert_composition_stability` | `rsi_wave_y6_norm_imbalance_and_gate_drift` | `MIXED_OR_NEUTRAL_RESULTS_RECORDED` | `rsi_wave_y6v3_prompt_locked_super_pareto` | `TRACK_A_PROMPT_LOCKED_ROUTED_HEAD_UNIFIED_WIN_AND_TRACK_B_ACCELERATED_PARETO` |
| `multihop_latent_ood_parity_generalization` | `rsi_wave_z7_blind_latent_ood_drop` | `OOD_PARITY_DROP_10_OF_32_AND_FP16_EQ_INT8` | `rsi_wave_z8_noise_projected_ood_29_of_32` | `NOISE_PROJECTED_LATENT_OOD_29_OF_32_VERIFIED` |
| `multihop_latent_vs_fewshot_text_pareto` | `rsi_wave_z7_fewshot_text_accuracy_retraction` | `FEWSHOT_TEXT_HIGHER_ACCURACY` | `rsi_wave_z8_latent_beats_fewshot_text_acc_and_14p7x_speed` | `LATENT_256B_BEATS_16_32TOK_2SHOT_TEXT_ACC_AND_14P7X_SPEED` |
| `stacked_rsi_lockbox_v1_gen0_headroom` | `rsi_wave_r1_inline_formula_gen0_ceiling_no_advance` | `NO_ADVANCE` | `rsi_wave_r2_pure_prose_monotone_stacked_15_of_48` | `PURE_PROSE_MONOTONE_0_8_15_OF_48_QUAD_HYBRID_48_OF_48` |
| `unconstrained_thinking_token_budget_safety` | `rsi_wave_e4_unconstrained_thinking_no_advance` | `NO_ADVANCE` | `rsi_wave_e4b_capped_think_syntactic_egglog_31_of_32` | `ADVANCE_BLIND_LOCKBOX` |
| `zero_check_blind_lockbox_false_consensus` | `rsi_wave_x6_cross_model_lockbox_v2_no_advance` | `NO_ADVANCE` | `rsi_wave_e1_egglog_formal_blind_lockbox_v4` | `ADVANCE_BLIND_LOCKBOX` |

### Transitive Retractions (`18`) & Stale Beliefs (`5`)

| Stale Claim | Lab | Topic | Retracted/Superseded Root | Evidence Ref |
| --- | --- | --- | --- | --- |
| `legacy_harbor_shape_r13_projection` | `rsi-lab` | `harbor_shape_policy_line` | `harbor_shape_policy_line` | `rsi-lab/docs/vault/00-rsi-lab-overview.adoc` |
| `legacy_harbor_shape_r13_projection` | `rsi-lab` | `harbor_shape_policy_line` | `harbor_shape_policy_line` | `rsi-lab/docs/vault/01-wave-e-f-g-stacked-pure-binary-rsi.adoc` |
| `legacy_harbor_shape_r13_projection` | `rsi-lab` | `harbor_shape_policy_line` | `harbor_shape_policy_line` | `rsi-lab/docs/vault/02-pure-rust-migration-and-cuda-engine.adoc` |
| `rsi_pre_x2_release_readiness_note` | `rsi-lab` | `continual_multitask_r2_release_readiness` | `rsi_wave_v_bundle_hygiene_hold` | `rsi-lab/docs/vault/21-wave-v-test-time-program-synthesis-and-sealed-audit.adoc` |
| `rsi_wave_z6_multihop_zero_label_latent_supremacy` | `rsi-lab` | `multihop_zero_label_latent_supremacy` | `wave_z6_zeroshot_text_accuracy_supremacy` | `rsi-lab/docs/vault/34-wave-z6-multihop-zero-label-latent-supremacy.adoc` |

## 2. Egglog Minimal-Cost Extracted Hybrid Architectures

| Rank | Candidate | Initial Cost | Extracted Cost | Saving | Extracted Canonical Term |
| ---: | --- | ---: | ---: | ---: | --- |
| 1 | `arch-20-arch16-quad-pillar-verified-unification` | 429 | 42 | -387 | `(arch16_quad_pillar_verified_stack prompt_locked_routed_head alpha_res_zero_u_slot_256b egglog_formal_egraph_prover gen6_egglog_subroutines)` |
| 2 | `arch-16-tri-pillar-telepathic-modular-super-pareto` | 290 | 38 | -252 | `(tri_pillar_autonomous_rsi_stack prompt_locked_routed_head k4_soft_thought_telepathy cross_model_dual_dsl)` |
| 3 | `arch-19-precedence-egglog-m3-sleep-gen6-vm` | 201 | 75 | -126 | `(compose (precedence_egglog_m3_sleep precedence_natural_printer egglog_m3_equiv_forms) (egglog_compressed_gen6_vm rust_dsl gen6_egglog_subroutines))` |
| 4 | `arch-03-verified-growing-rwkv7-blind` | 178 | 55 | -123 | `(blind_certified (verified_growing_rwkv7 noble zero_init) falsifier_swarm)` |
| 5 | `arch-23-hard-pinned-sleep-latent-compounding` | 133 | 22 | -111 | `(hard_pinned_sleep_latent_26l_stack hard_pinned_alpha_res_zero_26l alpha_res_zero_u_slot_256b)` |
| 6 | `arch-04-sandboxed-fused-sssm-bt` | 131 | 31 | -100 | `(sandboxed_rsi_loop rwkv7 bounded_exec)` |
| 7 | `arch-24-cluster-6144-o1-rwkv7-swarm` | 117 | 20 | -97 | `(cluster_6144_o1_rwkv7_swarm rwkv7_o1_state_6144_cluster alpha_res_zero_u_slot_256b)` |
| 8 | `arch-18-egglog-formal-blind-zero-check-v4-v5` | 143 | 47 | -96 | `(blind_certified (egglog_formally_proved_consensus indent_preserved_native_ast egglog_formal_egraph_prover) falsifier_swarm)` |
| 9 | `arch-01-retractable-sssm-bt-fabric` | 126 | 35 | -91 | `(fabric_retractable_swarm delta_s fabric_delta_s)` |
| 10 | `arch-21-capped-think-syntactic-egglog-v6` | 109 | 23 | -86 | `(capped_think_syntactic_egglog_prover two_stage_capped_think_256_448 egglog_formal_egraph_prover)` |
| 11 | `arch-25-certified-rust-to-noble-lowering` | 106 | 23 | -83 | `(certified_rust_to_noble_lowered_vm rust_dsl_to_noble_cert_lowering noble)` |
| 12 | `arch-13-prompt-locked-super-pareto-hybrid` | 109 | 29 | -80 | `(super_pareto_hybrid_rwkv7_qwen3 prompt_locked_routed_head qwen3_8b_check_escalation)` |
| 13 | `arch-26-noble-ngraph-cert3-egglog3-bv64` | 100 | 22 | -78 | `(noble_egglog3_ngraph_cert3_dag_opt egglog3_ngraph_cert3_13_bv64_rules noble)` |
| 14 | `arch-27-hard-frontier-inkling-priority-diff-repair` | 99 | 22 | -77 | `(hard_frontier_inkling_diff_repair_stack inkling_priority_diff_repair_n88 egglog_formal_egraph_prover)` |
| 15 | `arch-05-formally-verified-rust-dsl-vm` | 110 | 52 | -58 | `(blind_certified (formally_verified_skill_vm rust_dsl aeneas) falsifier_swarm)` |
| 16 | `arch-08-typed-steel-ucan-bridge` | 130 | 75 | -55 | `(blind_certified (typed_steel_bridge sexpr kamacite_basalt) falsifier_swarm)` |
| 17 | `arch-15-cross-model-blind-zero-check-consensus` | 102 | 48 | -54 | `(blind_certified (cross_model_zero_check_consensus model_a_rust_dsl model_b_py_dsl) falsifier_swarm)` |
| 18 | `arch-17-noise-projected-256b-latent-beyond-text` | 76 | 24 | -52 | `(noise_projected_latent_256b alpha_res_zero_u_slot_256b multihop_filler_invariant)` |
| 19 | `arch-14-multihop-trained-latent-telepathy` | 78 | 26 | -52 | `(trained_multihop_latent_telepathy k4_soft_thought_telepathy multihop_filler_invariant)` |
| 20 | `arch-07-valence-attested-campaign-frontier` | 101 | 49 | -52 | `(blind_certified (valence_attested_frontier campaign_core valence) falsifier_swarm)` |
| 21 | `arch-02-quarantined-sleep-skill-loop` | 132 | 80 | -52 | `(compose (skill_vm rust_dsl) (quarantined_sleep_lora dev_traces data_lab_sha256))` |
| 22 | `arch-22-stacked-egglog-m3-overfitting-shield` | 72 | 22 | -50 | `(stacked_egglog_m3_immune_sleep stacked_gen2_egglog_m3_shield precedence_natural_printer)` |
| 23 | `arch-28-z11-r2-monotone-hardpin-stack` | 69 | 21 | -48 | `(z11_r2_monotone_hardpin_rsi_stack monotone_pure_prose_stacked_sleep hard_pinned_alpha_res_zero_26l)` |
| 24 | `arch-10-nullspace-sleep-routed-expert` | 74 | 30 | -44 | `(zero_regression_sleep_consolidated routed_sparse_expert nullspace_lm_head)` |
| 25 | `arch-06-seam-refactored-rust-dsl-sleep` | 142 | 99 | -43 | `(compose (sleep_consolidate dev_traces lora) (seam_refactored_skill_vm rust_dsl vein))` |
| 26 | `arch-11-frozen-rwkv7-discrete-swarm-comms` | 74 | 37 | -37 | `(frozen_backbone_comms rwkv7 compact_discrete_program_or_text)` |
| 27 | `arch-09-zero-drift-grow-rwkv7-24l-to-26l` | 54 | 25 | -29 | `(exact_zero_drift_grown_26l rwkv7_26l_plus_6p94pct birth_drift_zero)` |
| 28 | `arch-12-zero-check-symmetric-dual-dsl-repair` | 56 | 27 | -29 | `(counterexample_repaired_consensus_100pct rust_dsl python_subset_dsl)` |

## 3. Top Ranked Cross-Lab Novel Hypotheses (`127` Total)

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
| 10 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/epistemic-foraging-lockbox-v1-consumption/aggregate_verdict.json` |
| 11 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/epistemic-foraging-lockbox-v2-consumption/aggregate_verdict.json` |
| 12 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/epistemic-foraging-lockbox-v3-consumption/aggregate_verdict.json` |
| 13 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/epistemic-foraging-lockbox-v4-consumption/aggregate_verdict.json` |
| 14 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/epistemic-foraging-v2-lockbox-v4-consumption/aggregate_verdict.json` |
| 15 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/latent-multihop-lockbox-v1-consumption/aggregate_verdict.json` |
| 16 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/latent-multihop-lockbox-v2-consumption/aggregate_verdict.json` |
| 17 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/latent-multihop-lockbox-v3-consumption/aggregate_verdict.json` |
| 18 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/rsi-lockbox-v1-consumption/aggregate_verdict.json` |
| 19 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/rsi-lockbox-v2-consumption/aggregate_verdict.json` |
| 20 | `hyp-blind_lockbox-c9dd28df` | 160 | `measured_evidence` | `rsi-lab:gen1_sparse_public_check_forged_claims_2_of_48` | `environment-lab:single_use_blind_lockbox_grader` | `environment-lab/evidence/rsi-lockbox-v3-consumption/aggregate_verdict.json` |

