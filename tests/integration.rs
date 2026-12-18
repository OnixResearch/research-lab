#![forbid(unsafe_code)]

use research_lab::json::parse_json;
use research_lab::mneme_ingest::{assert_no_host_paths, IngestConfig};
use research_lab::{run_reconcile, ReconcileOptions};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_test_root(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("research_lab_test_{tag}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn seed_synthetic_workspace(root: &Path) -> (PathBuf, PathBuf) {
    let rsi = root.join("rsi-lab");
    let vault = rsi.join("docs").join("vault");
    fs::create_dir_all(&vault).unwrap();

    fs::write(
        vault.join("00-overview.adoc"),
        "= Overview\n:scope: rsi-lab\n:updated: 2026-11-27\n\n\
         | `served-parent-20261121` | `CLOSED` | `STOP` | `0.015` | `5/5`\n\
         | `beyond-rules-20261122` | `ACTIVE` | `ADVANCE` | `0.035` | `0/5`\n",
    )
    .unwrap();
    fs::write(
        vault.join("01-beyond-rules.adoc"),
        "= Beyond Rules\n:campaign: beyond-rules-20261122\n\n\
         Prior harbor_shape campaign hit STOP/CLOSED.\n\
         R2b in-place overwrite caused collateral flips.\n",
    )
    .unwrap();
    fs::write(
        vault.join("21-wave-v.adoc"),
        "= Wave V\n\nVerdict: HOLD_FOR_BUNDLE_HYGIENE_AND_SEALED_RUNTIME_EVAL and GO_GEN5_TTS_PROGRAM_SYNTHESIS_VERIFIED.\n\
         Fixed schema collision and self-assign register clobber. arXiv:2611.18856.\n",
    )
    .unwrap();
    fs::write(
        vault.join("22-wave-w.adoc"),
        "= Wave W\n\nVerdict: PASS_P1_PACKAGING_HYGIENE_RESOLVED and ADVANCE_BLIND_LOCKBOX.\n\
         Fast-weight updates need mneme retraction guards.\n",
    )
    .unwrap();

    let onix = root.join("OnixResearch");
    fs::create_dir_all(
        onix.join("memory-lab")
            .join("evidence")
            .join("fast-weight-vs-retractable"),
    )
    .unwrap();
    fs::write(
        onix.join("memory-lab")
            .join("evidence")
            .join("fast-weight-vs-retractable")
            .join("manifest.json"),
        r#"{"schema":"memory-lab.fast-weight-vs-retractable-evidence.v1","scope":"Fast-weight vs retractable selective retraction"}"#,
    )
    .unwrap();

    fs::create_dir_all(
        onix.join("data-lab")
            .join(".cairn")
            .join("changes")
            .join("add-crypto-split"),
    )
    .unwrap();
    fs::write(
        onix.join("data-lab")
            .join(".cairn")
            .join("changes")
            .join("add-crypto-split")
            .join("proposal.md"),
        "# Why\nOpen no-go blocker: non-cryptographic manifest-only split audit.\n",
    )
    .unwrap();

    fs::create_dir_all(
        onix.join("environment-lab")
            .join("evidence")
            .join("rwkv-walls-lockbox-v1-consumption"),
    )
    .unwrap();
    fs::write(
        onix.join("environment-lab")
            .join("evidence")
            .join("rwkv-walls-lockbox-v1-consumption")
            .join("aggregate_verdict.json"),
        r#"{"arms":[{"arm_id":"candidate","passed":123,"total":128}]}"#,
    )
    .unwrap();

    (rsi, onix)
}

#[test]
fn end_to_end_reconcile_determinism_and_hygiene() {
    let root = temp_test_root("e2e");
    let (rsi, onix) = seed_synthetic_workspace(&root);

    let out1 = root.join("run1");
    let out2 = root.join("run2");
    let cairn_out = root.join("cairn_changes");

    let opts1 = ReconcileOptions {
        ingest: IngestConfig {
            rsi_lab_dir: rsi.clone(),
            onix_root_dir: onix.clone(),
            mneme_workspace_dir: None,
            mneme_snapshot_file: None,
            mneme_scope: None,
            mneme_at: None,
            mneme_bin: None,
            offline: true,
            include_org_catalog: true,
        },
        out_dir: out1.clone(),
        cairn_changes_out: Some(cairn_out.clone()),
        max_cairn_proposals: 3,
    };
    let s1 = run_reconcile(&opts1).expect("run 1 succeeds");

    assert_eq!(s1.vault_notes_count, 4);
    assert!(!s1.mneme_live_cli_active);
    assert!(
        s1.contradictions_count >= 1,
        "expected cross-lab contradiction"
    );
    assert!(
        s1.resolved_supersessions_count >= 1,
        "expected Wave V -> Wave W resolved supersession"
    );
    assert!(s1.retracted_transitive_count >= 1);
    assert!(s1.stale_beliefs_count >= 1);
    assert!(s1.failure_bridges_count >= 1);
    assert!(s1.novel_hypotheses_count >= 1);
    assert!(s1.egraph_eclasses >= 10);
    assert_eq!(s1.cairn_proposals_created.len(), 3);

    // Every emitted artifact must exist, be valid, and contain ZERO host-local paths.
    for fname in [
        "RECONCILIATION_AND_HYPOTHESES.json",
        "HYPOTHESES.md",
        "datalog_facts.dl",
        "egglog_rules.egg",
        "COMPLETE",
    ] {
        let content = fs::read_to_string(out1.join(fname)).expect(fname);
        assert_no_host_paths(&content, fname).expect("zero host paths");
    }
    let parsed_json =
        parse_json(&fs::read_to_string(out1.join("RECONCILIATION_AND_HYPOTHESES.json")).unwrap())
            .expect("valid report JSON");
    assert_eq!(
        parsed_json.get("cairn_spec_id").and_then(|v| v.as_str()),
        Some("vault-reconciler-v1")
    );

    // Refuses to overwrite existing non-empty output directory.
    assert!(run_reconcile(&opts1).is_err());

    // Second run into fresh directory is bit-for-bit identical!
    let opts2 = ReconcileOptions {
        out_dir: out2.clone(),
        cairn_changes_out: None,
        ..opts1
    };
    let s2 = run_reconcile(&opts2).expect("run 2 succeeds");
    assert_eq!(s1.artifacts.len(), s2.artifacts.len());
    for (a, b) in s1.artifacts.iter().zip(s2.artifacts.iter()) {
        assert_eq!(a.file, b.file);
        assert_eq!(
            a.sha256, b.sha256,
            "bit-exact determinism failed for {}",
            a.file
        );
    }

    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn live_mneme_cli_bridge_and_vault_notes_26_to_28_laws() {
    use std::os::unix::fs::PermissionsExt;

    let root = temp_test_root("bridge_laws");
    let (rsi, onix) = seed_synthetic_workspace(&root);
    let vault = rsi.join("docs").join("vault");

    fs::write(
        vault.join("26-wave-z2-x3de.adoc"),
        "= Wave Z2 & X3-d/X3-e\n\nVerdicts: LATENT_INTERFERENCE_NO_SIGNIFICANT_TRANSFER_OVER_SOLO, \
         GO_ZERO_CHK_DUAL_LANG_VERIFIED_SUITE_SATURATED_FOR_INKLING2, \
         LIVE_DIFF_REPAIR_VERIFIED_100PCT_PRECISION_WITH_ASYMMETRIC_LISP_RECALL_LOSS.\n",
    )
    .unwrap();
    fs::write(
        vault.join("27-wave-y5-y1.adoc"),
        "= Wave Y5+Y1\n\nVerdict: GROWTH_EXACT_ZERO_DRIFT_AND_SLEEP_CONSOLIDATION_IMPROVED_SYNTHESIS_AND_NLL.\n",
    )
    .unwrap();
    fs::write(
        vault.join("28-wave-z3.adoc"),
        "= Wave Z3\n\nVerdict: LATENT_BRIDGE_NO_SIGNIFICANT_TRANSFER_OVER_SOLO_BRIDGE.\n",
    )
    .unwrap();

    let mneme_dir = root.join("fake-mneme-vault");
    fs::create_dir_all(&mneme_dir).unwrap();
    let mock_bin = root.join("mock-mneme.sh");
    fs::write(
        &mock_bin,
        r#"#!/bin/sh
case "$1:$2" in
  workspace:status)
    echo '{"revision":"5690aa51025c80e5b780a40c7cdf053e","sequence":53,"recordCount":2,"blobCount":6,"eligibilityGeneration":1,"pendingPublications":0}'
    ;;
  workspace:snapshot)
    echo '{"manifestDigest":"3ff3781f","parent":"3fef74a2","eligibilityGeneration":1,"records":[{"recordId":"doc28","revisionId":"rev28","kind":"document","scope":"project:rsi-lab"},{"recordId":"src28","revisionId":"srev28","kind":"source-revision","scope":"project:rsi-lab"}]}'
    ;;
  memory:beliefs)
    echo '{"revision":"5690aa51025c80e5b780a40c7cdf053e","scope":"project:rsi-lab","at":"2026-11-28T23:59:59Z","beliefs":[{"recordId":"asrt_y5","revisionId":"ar1","subject":"subj_rwkv7","predicate":"zero_drift_grow","value":"0.0_birth_drift","stance":"affirm","lifecycle":"accepted","origin":"direct","assertedBy":"wave-y5","scope":"project:rsi-lab","evidence":["ev1"],"supersededBy":null}]}'
    ;;
  memory:conflicts)
    echo '{"revision":"5690aa51025c80e5b780a40c7cdf053e","scope":"project:rsi-lab","at":"2026-11-28T23:59:59Z","conflicts":[{"subject":"subj_comms","predicate":"post_hoc_latent_beats_text","assertions":[{"recordId":"asrt_z0","revisionId":"ar2","subject":"subj_comms","predicate":"post_hoc_latent_beats_text","value":"true","stance":"affirm","lifecycle":"disputed","origin":"direct","assertedBy":"prior","scope":"project:rsi-lab","evidence":[]},{"recordId":"asrt_z3","revisionId":"ar3","subject":"subj_comms","predicate":"post_hoc_latent_beats_text","value":"false","stance":"deny","lifecycle":"disputed","origin":"direct","assertedBy":"wave-z3","scope":"project:rsi-lab","evidence":[]}]}]}'
    ;;
  memory:corroboration)
    echo '{"revision":"5690aa51025c80e5b780a40c7cdf053e","independentSupports":2,"sharedAncestry":false,"roots":[{"source":"src27","revision":"r27"},{"source":"src28","revision":"r28"}]}'
    ;;
  document:extract)
    echo '{"candidates":[{"document":"doc28","originPath":"rsi-lab/28-wave-z3-compact-latent-bridge.adoc","revision":"rev28","source":"src28","span":{"start":0,"end":40},"text":"Wave Z3","occurrences":[]}]}'
    ;;
  *)
    exit 1
    ;;
esac
"#,
    )
    .unwrap();
    let mut perms = fs::metadata(&mock_bin).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&mock_bin, perms).unwrap();

    let out_live = root.join("out_live");
    let opts_live = ReconcileOptions {
        ingest: IngestConfig {
            rsi_lab_dir: rsi.clone(),
            onix_root_dir: onix.clone(),
            mneme_workspace_dir: Some(mneme_dir.clone()),
            mneme_snapshot_file: None,
            mneme_scope: None,
            mneme_at: None,
            mneme_bin: Some(mock_bin.clone()),
            offline: false,
            include_org_catalog: true,
        },
        out_dir: out_live.clone(),
        cairn_changes_out: None,
        max_cairn_proposals: 0,
    };

    let summary = run_reconcile(&opts_live).expect("live bridge run succeeds");
    assert_eq!(summary.vault_notes_count, 7);
    assert!(summary.mneme_live_cli_active);
    assert_eq!(summary.mneme_beliefs_count, 1);
    assert_eq!(summary.mneme_conflicts_count, 1);
    assert_eq!(summary.mneme_corroborations_count, 3);
    assert_eq!(summary.mneme_extraction_candidates_count, 1);

    let report_text =
        fs::read_to_string(out_live.join("RECONCILIATION_AND_HYPOTHESES.json")).unwrap();
    assert_no_host_paths(&report_text, "live report json").unwrap();
    let report = parse_json(&report_text).unwrap();

    assert_eq!(
        report
            .get("mneme_bridge")
            .and_then(|v| v.get("live_cli_active"))
            .and_then(|v| v.as_bool()),
        Some(true)
    );
    assert_eq!(
        report
            .get("provenance_attribution")
            .and_then(|v| v.get("mneme_native"))
            .and_then(|v| v.get("engine"))
            .and_then(|v| v.as_str()),
        Some("mneme_native_cli")
    );
    assert_eq!(
        report
            .get("provenance_attribution")
            .and_then(|v| v.get("egglog_saturation"))
            .and_then(|v| v.get("engine"))
            .and_then(|v| v.as_str()),
        Some("research_lab_egglog_egraph")
    );

    // Verify all 4 new Vault Notes 26-28 Egglog empirical laws extracted in the live report.
    let extracted_terms: Vec<String> = summary
        .top_hybrids
        .iter()
        .map(|h| h.extracted_sexpr.clone())
        .collect();
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("exact_zero_drift_grown_26l")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("zero_regression_sleep_consolidated")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("compact_discrete_program_or_text")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("counterexample_repaired_consensus_100pct")));

    // Verify `--offline` suppresses live CLI even when vault dir and binary are provided.
    let out_offline = root.join("out_offline");
    let mut opts_offline = opts_live;
    opts_offline.ingest.offline = true;
    opts_offline.out_dir = out_offline;
    let offline_summary = run_reconcile(&opts_offline).expect("offline run succeeds");
    assert!(!offline_summary.mneme_live_cli_active);
    assert_eq!(offline_summary.mneme_beliefs_count, 0);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn sprint2_vault_notes_29_to_35_laws_and_tri_pillar_egraph_extraction() {
    let root = temp_test_root("sprint2_notes");
    let rsi = root.join("rsi-lab");
    let onix = root.join("OnixResearch");
    let vault = rsi.join("docs/vault");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&onix).unwrap();

    fs::write(
        vault.join("29-wave-x3f.adoc"),
        "= Wave X3-f\n\nWave X3-f symmetric Rust-DSL <-> Python-subset AST recovered 32/32 with 0 false consensus.\n",
    )
    .unwrap();
    fs::write(
        vault.join("30-wave-y6.adoc"),
        "= Wave Y6\n\nWave Y6 diagnosed 7.95x lm_head norm imbalance. Verdict: MIXED_OR_NEUTRAL_RESULTS_RECORDED.\n",
    )
    .unwrap();
    fs::write(
        vault.join("31-wave-z4.adoc"),
        "= Wave Z4\n\nWave Z4 Layer-0 input-injected latent telepathy survived F=128 filler tokens.\n",
    )
    .unwrap();
    fs::write(
        vault.join("32-wave-z5.adoc"),
        "= Wave Z5\n\nWave Z5 compressed K=4 latent telepathy lifted RSI synthesis to 36/36.\n",
    )
    .unwrap();
    fs::write(
        vault.join("33-wave-y6v2.adoc"),
        "= Wave Y6-v2\n\nWave Y6-v2 achieved check-gated Pareto dominance over Qwen3-8B.\n",
    )
    .unwrap();
    fs::write(
        vault.join("34-wave-z6.adoc"),
        "= Wave Z6\n\nWave Z6 multi-hop zero-label latent supremacy beat live English text by +81.25 pp.\n",
    )
    .unwrap();
    fs::write(
        vault.join("35-wave-y6v3-x5.adoc"),
        "= Wave Y6-v3 & Wave X5\n\nVerdict: TRACK_A_PROMPT_LOCKED_ROUTED_HEAD_UNIFIED_WIN_AND_TRACK_B_ACCELERATED_PARETO.\nWave X5 blind lockbox verdict: NO_ADVANCE (4/8 correlated same-model false consensus).\n",
    )
    .unwrap();

    let out_dir = root.join("out_sprint2");
    let opts = ReconcileOptions {
        ingest: IngestConfig {
            rsi_lab_dir: rsi,
            onix_root_dir: onix,
            mneme_workspace_dir: None,
            mneme_snapshot_file: None,
            mneme_scope: None,
            mneme_at: None,
            mneme_bin: None,
            offline: true,
            include_org_catalog: false,
        },
        out_dir: out_dir.clone(),
        cairn_changes_out: None,
        max_cairn_proposals: 0,
    };
    let summary = run_reconcile(&opts).expect("sprint2 reconcile succeeds");
    assert_eq!(summary.vault_notes_count, 7);
    assert!(summary.egraph_saturated_cleanly);
    assert!(summary.resolved_supersessions_count >= 1);

    let extracted_terms: Vec<String> = summary
        .top_hybrids
        .iter()
        .map(|h| h.extracted_sexpr.clone())
        .collect();
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("super_pareto_hybrid_rwkv7_qwen3")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("trained_multihop_latent_telepathy")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("cross_model_zero_check_consensus")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("tri_pillar_autonomous_rsi_stack")));

    let egg_src = fs::read_to_string(out_dir.join("egglog_rules.egg")).unwrap();
    assert!(egg_src.contains("tri_pillar_autonomous_rsi_stack"));
    assert_no_host_paths(&egg_src, "egglog_rules.egg").unwrap();

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn sprint3_to_5_vault_notes_36_to_42_laws_supersessions_retractions_and_quad_pillar() {
    let root = temp_test_root("sprint3_5_notes");
    let rsi = root.join("rsi-lab");
    let onix = root.join("OnixResearch");
    let vault = rsi.join("docs/vault");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&onix).unwrap();

    fs::write(
        vault.join("34-wave-z6.adoc"),
        "= Wave Z6\n\nWave Z6 multi-hop zero-label latent supremacy beat zero-shot English text.\n",
    )
    .unwrap();
    fs::write(
        vault.join("35-wave-y6v3-x5.adoc"),
        "= Wave Y6-v3 & Wave X5\n\nVerdict: TRACK_A_PROMPT_LOCKED_ROUTED_HEAD_UNIFIED_WIN_AND_TRACK_B_ACCELERATED_PARETO.\nWave X5 verdict: NO_ADVANCE.\n",
    )
    .unwrap();
    fs::write(
        vault.join("36-wave-z7.adoc"),
        "= Wave Z7\n\nWave Z7 blind latent-multihop-lockbox-v1 verdict: ADVANCE_BLIND_LOCKBOX and FEWSHOT_TEXT_HIGHER_ACCURACY.\n\
         2-shot text hit 32/32; FP16 512B == INT8 256B at 10/32 falsifying wire quantization ceiling.\n",
    )
    .unwrap();
    fs::write(
        vault.join("37-wave-x6-y7.adoc"),
        "= Wave X6 & Wave Y7\n\nWave X6 cross-model blind lockbox v2 honest verdict: NO_ADVANCE (3/8 shared false consensus).\n\
         Wave Y7 scaled continual E = 3 prompt-locked modular RWKV-7 to 1.641x Pareto speedup.\n",
    )
    .unwrap();
    fs::write(
        vault.join("38-wave-z8.adoc"),
        "= Wave Z8\n\nWave Z8 noise-projected alpha_res = 0.0 + u_slot 256 B INT8 leaped OOD 10/32 -> 29/32 and beat strong 16/32-tok 2-shot text at 14.7x faster compose.\n",
    )
    .unwrap();
    fs::write(
        vault.join("39-wave-x7-y8.adoc"),
        "= Wave X7 & Wave Y8\n\nWave X7 isolated false consensus to stripped zero-indent bullets (8/8 indented vs 2/8 flat) and falsified bespoke 220-tok SPEC_IR (121/128 compile faults, NO_ADVANCE).\n\
         Wave Y8 Track C pilot verdict: WAVE_Y8_MIXED_OR_NEGATIVE_RECORDED.\n",
    )
    .unwrap();
    fs::write(
        vault.join("40-wave-e1-e2.adoc"),
        "= Waves E1 & E2\n\nWave E1 live Egglog formal equivalence on zero-chk-sym-lockbox-v4 achieved FIRST blind zero-check ADVANCE_BLIND_LOCKBOX (24/24 formal proofs, 0 false consensus, 4 bugs beyond fuzz).\n\
         Wave E2 discovered 3 nested Gen-6 subroutines (-47.3% bytecode, 100% preserved) while isolating full-paren sleep mismatch.\n",
    )
    .unwrap();
    fs::write(
        vault.join("41-wave-e3-e4.adoc"),
        "= Waves E3 & E4\n\nWave E3 precedence-aware M = 3 Egglog sleep consolidation jumped +38.9 pp (34/36 vs 20/36 base & 1-form, p = 6.10e-5, 12/12 ret).\n\
         Wave E4 replicated 27/32 Egglog formal proofs on lockbox v5 catching 2 silent Qwen3-8B bugs while archiving unconstrained 896-tok thinking truncation (62/64, NO_ADVANCE).\n",
    )
    .unwrap();
    fs::write(
        vault.join("42-wave-z9.adoc"),
        "= Wave Z9\n\nWave Z9 full arch-16 quad-pillar unification verdict: ADVANCE_ARCH16_QUAD_PILLAR_VERIFIED (15x leap over Y8 Track C, 24/24 @ 1.553x E2E, 24/24 formal Egglog proofs, -44.8% bytecode).\n",
    )
    .unwrap();

    let out_dir = root.join("out_sprint3_5");
    let opts = ReconcileOptions {
        ingest: IngestConfig {
            rsi_lab_dir: rsi,
            onix_root_dir: onix,
            mneme_workspace_dir: None,
            mneme_snapshot_file: None,
            mneme_scope: None,
            mneme_at: None,
            mneme_bin: None,
            offline: true,
            include_org_catalog: true,
        },
        out_dir: out_dir.clone(),
        cairn_changes_out: None,
        max_cairn_proposals: 0,
    };
    let summary = run_reconcile(&opts).expect("sprint 3-5 reconcile succeeds");
    assert_eq!(summary.vault_notes_count, 9);
    assert!(summary.egraph_saturated_cleanly);
    // 5 Sprint 3-5 supersessions: Z7->Z8 OOD, Z7->Z8 few-shot text, X6->E1 lockbox, E2->E3 sleep, Y8->Z9 quad-pillar
    assert!(
        summary.resolved_supersessions_count >= 5,
        "expected >= 5 Sprint 3-5 resolved supersessions, got {}",
        summary.resolved_supersessions_count
    );
    // Retractions include Z6 zero-shot text claim (transitively marking Z6 stale!), FP16 ceiling, bespoke SPEC_IR, unconstrained 896-tok thinking
    assert!(summary.retracted_transitive_count >= 5);
    assert!(summary.stale_beliefs_count >= 1);

    let extracted_terms: Vec<String> = summary
        .top_hybrids
        .iter()
        .map(|h| h.extracted_sexpr.clone())
        .collect();
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("noise_projected_latent_256b")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("egglog_formally_proved_consensus")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("precedence_egglog_m3_sleep")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("egglog_compressed_gen6_vm")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("arch16_quad_pillar_verified_stack")));

    // Rank #1 hybrid must be Wave Z9's verified Quad-Pillar stack!
    assert_eq!(
        summary.top_hybrids[0].candidate_id,
        "arch-20-arch16-quad-pillar-verified-unification"
    );

    for fname in [
        "RECONCILIATION_AND_HYPOTHESES.json",
        "HYPOTHESES.md",
        "datalog_facts.dl",
        "egglog_rules.egg",
        "COMPLETE",
    ] {
        let content = fs::read_to_string(out_dir.join(fname)).expect(fname);
        assert_no_host_paths(&content, fname).expect("zero host paths");
    }

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn onix_egglog_reusable_library_api_end_to_end() {
    use research_lab::onix_egglog::{
        diff_eclasses, Atom, CostModel, EgglogSession, Literal, Pat, RecExpr, RewriteRule, Rule,
        SaturationConfig, Term,
    };

    let mut cost = CostModel::with_default_cost(10);
    cost.set_op_cost("clamp", 4)
        .set_op_cost("min", 8)
        .set_op_cost("max", 8)
        .set_op_cost("x", 1)
        .set_op_cost("lo", 1)
        .set_op_cost("hi", 1);

    let mut session = EgglogSession::with_cost_model(cost);
    session.datalog_mut().add_fact("bounds_ordered", &["lo_hi"]);
    session.datalog_mut().add_rule(Rule::new(
        Atom::new("can_fuse_clamp", vec![Term::var("Tag")]),
        vec![Literal::Positive(Atom::new(
            "bounds_ordered",
            vec![Term::var("Tag")],
        ))],
    ));
    session.add_rewrite(RewriteRule {
        name: "fuse-min-max-clamp".to_string(),
        lhs: Pat::app(
            "min",
            vec![
                Pat::app("max", vec![Pat::var("v"), Pat::leaf("lo")]),
                Pat::leaf("hi"),
            ],
        ),
        rhs: Pat::app(
            "clamp",
            vec![Pat::var("v"), Pat::leaf("lo"), Pat::leaf("hi")],
        ),
        required_facts: vec!["guard:lo_hi".to_string()],
        rationale: "Fuse nested min(max(v, lo), hi) into clamp(v, lo, hi)".to_string(),
    });

    let nested = RecExpr::app(
        "min",
        vec![
            RecExpr::app("max", vec![RecExpr::atom("x"), RecExpr::atom("lo")]),
            RecExpr::atom("hi"),
        ],
    );
    let clamped = RecExpr::app(
        "clamp",
        vec![RecExpr::atom("x"), RecExpr::atom("lo"), RecExpr::atom("hi")],
    );
    let buggy = RecExpr::app(
        "clamp",
        vec![RecExpr::atom("x"), RecExpr::atom("hi"), RecExpr::atom("lo")],
    );

    let nid = session.add_expr(&nested);
    let cid = session.add_expr(&clamped);
    let bid = session.add_expr(&buggy);

    let (dl, sat) = session
        .saturate_with_datalog(
            SaturationConfig::default(),
            &[("can_fuse_clamp", 0, "guard:")],
        )
        .expect("datalog + egglog saturation succeeds");
    assert!(dl.idb_facts_derived >= 1);
    assert!(sat.saturated_cleanly);
    assert!(session.are_equivalent(nid, cid));
    assert!(!session.are_equivalent(nid, bid));

    let (best_cost, best_expr) = session.extract_best(nid).unwrap();
    assert_eq!(best_expr.to_sexpr(), "(clamp x lo hi)");
    assert_eq!(best_cost, 7);

    let diff = diff_eclasses(session.egraph(), session.cost_model(), nid, bid);
    assert!(!diff.equivalent);
    assert_eq!(diff.minimal_mismatches.len(), 2);
    assert_eq!(diff.minimal_mismatches[0].path, "root.clamp[1]");
    assert_eq!(diff.minimal_mismatches[1].path, "root.clamp[2]");
}

#[test]
fn sprint6_vault_notes_43_and_44_supersessions_retractions_and_egglog_laws() {
    let root = temp_test_root("sprint6_notes");
    let rsi = root.join("rsi-lab");
    let onix = root.join("OnixResearch");
    let vault = rsi.join("docs/vault");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&onix).unwrap();

    fs::write(
        vault.join("41-wave-e3-e4.adoc"),
        "= Waves E3 & E4\n\nWave E3 precedence-aware M = 3 Egglog sleep consolidation jumped +38.9 pp (34/36).\n\
         Wave E4 replicated 27/32 Egglog formal proofs on lockbox v5 while archiving unconstrained 896-tok thinking truncation (62/64, NO_ADVANCE).\n",
    )
    .unwrap();
    fs::write(
        vault.join("43-wave-e4b.adoc"),
        "= Wave E4b: 2-Stage Hard-Capped Thinking\n\nWave E4b achieved ADVANCE_BLIND_LOCKBOX on zero-chk-sym-lockbox-v6 (31/32 = 96.9%, 0/40 truncations, 5 live syntactic-diff Egglog rewrite proofs, 7/8 E-class repairs, 0 false consensus).\n",
    )
    .unwrap();
    fs::write(
        vault.join("44-wave-r1-z10.adoc"),
        "= Waves R1 & Z10\n\nWave R1 stacked Gen-0->Gen-1->Gen-2 Egglog M = 3 sleep overfitting immunity beat 1-form ablation +25 pp (48/48 vs 36/48, p = 2.44e-4; honest Gen-0 ceiling NO_ADVANCE).\n\
         Wave Z10 compounding latent telepathy + Egglog sleep achieved ADVANCE_BLIND_LOCKBOX on latent-multihop-lockbox-v2 (18/32, +4/-0 VM sleep compounding) while exposing alpha_res = 0.0 hard-pin requirement.\n",
    )
    .unwrap();

    let out_dir = root.join("out_sprint6");
    let opts = ReconcileOptions {
        ingest: IngestConfig {
            rsi_lab_dir: rsi,
            onix_root_dir: onix,
            mneme_workspace_dir: None,
            mneme_snapshot_file: None,
            mneme_scope: None,
            mneme_at: None,
            mneme_bin: None,
            offline: true,
            include_org_catalog: true,
        },
        out_dir: out_dir.clone(),
        cairn_changes_out: None,
        max_cairn_proposals: 0,
    };
    let summary = run_reconcile(&opts).expect("sprint 6 reconcile succeeds");
    assert_eq!(summary.vault_notes_count, 3);
    assert!(summary.egraph_saturated_cleanly);
    // Wave E4 unconstrained thinking -> Wave E4b 2-stage capped thinking supersession resolved!
    assert!(
        summary.resolved_supersessions_count >= 1,
        "expected E4 -> E4b resolved supersession, got {}",
        summary.resolved_supersessions_count
    );
    // Retractions include unconstrained 896-tok thinking, inline formula Gen-0 headroom, and DEV-val alpha_res selection
    assert!(summary.retracted_transitive_count >= 3);

    let extracted_terms: Vec<String> = summary
        .top_hybrids
        .iter()
        .map(|h| h.extracted_sexpr.clone())
        .collect();
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("capped_think_syntactic_egglog_prover")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("stacked_egglog_m3_immune_sleep")));
    assert!(extracted_terms
        .iter()
        .any(|t| t.contains("hard_pinned_sleep_latent_26l_stack")));

    for fname in [
        "RECONCILIATION_AND_HYPOTHESES.json",
        "HYPOTHESES.md",
        "datalog_facts.dl",
        "egglog_rules.egg",
        "COMPLETE",
    ] {
        let content = fs::read_to_string(out_dir.join(fname)).expect(fname);
        assert_no_host_paths(&content, fname).expect("zero host paths");
    }

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn sprint7_to_9_vault_notes_45_to_50_and_noble_ngraph_cert3_laws() {
    let root = temp_test_root("sprint7_9_notes");
    let rsi = root.join("rsi-lab");
    let onix = root.join("OnixResearch");
    let vault = rsi.join("docs/vault");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&onix).unwrap();

    fs::write(
        vault.join("44-wave-r1-z10.adoc"),
        "= Waves R1 & Z10\n\nWave R1 stacked Egglog M = 3 overfitting immunity (NO_ADVANCE Gen-0 ceiling).\nWave Z10 alpha_res = 0.0 hard-pin (18/32 ADVANCE_BLIND_LOCKBOX).\n",
    )
    .unwrap();
    fs::write(
        vault.join("45-wave-z11-r2.adoc"),
        "= Waves Z11 & R2\n\nWave Z11 hard-pinned alpha_res = 0.0 achieved 27/32 ADVANCE_BLIND_LOCKBOX (+6/-0 VM sleep compounding).\nWave R2 pure-prose monotone stacked RSI achieved 0 -> 8 -> 15/48 and 48/48 Quad-Hybrid (formal NO_ADVANCE).\n",
    )
    .unwrap();
    fs::write(
        vault.join("46-wave-e5.adoc"),
        "= Wave E5\n\nWave E5 4-register lockbox v7 isolated the 448-token code-length cliff (NO_ADVANCE, 0 false consensus).\n",
    )
    .unwrap();
    fs::write(
        vault.join("47-wave-s2.adoc"),
        "= Wave S2\n\nWave S2 ran 2,048 live RWKV-7 agents on 1 GB10 at 2,398 tok/s with O(1) context invariance.\n",
    )
    .unwrap();
    fs::write(
        vault.join("48-wave-n1-h1.adoc"),
        "= Waves N1 & H1\n\nWave N1 noble-lang vs Rust-DSL vs Steel showed 0/60 zero-prior Noble synthesis and 92.9% Steel==Rust consensus.\nWave H1 established the N = 88 HumanEval+ / compiler-lab / Rust SWE hard frontier.\n",
    )
    .unwrap();
    fs::write(
        vault.join("49-wave-s3.adoc"),
        "= Wave S3\n\nWave S3 ran 6,144 live RWKV-7 agents across 3-Spark cluster at 7,360 tok/s (99.03% overlap).\n",
    )
    .unwrap();
    fs::write(
        vault.join("50-wave-n2-h2.adoc"),
        "= Waves N2 & H2\n\nWave N2 certified Rust->Noble lowering jumped 33/36 (91.7%) and Egglog M=3 Noble sleep cut NLL -0.473 nats.\nWave H2 hit 70/88 (79.55%) hard frontier record with 9/16 Multi-File Rust SWE.\n",
    )
    .unwrap();

    let out_dir = root.join("out_sprint7_9");
    let opts = ReconcileOptions {
        ingest: IngestConfig {
            rsi_lab_dir: rsi,
            onix_root_dir: onix,
            mneme_workspace_dir: None,
            mneme_snapshot_file: None,
            mneme_scope: None,
            mneme_at: None,
            mneme_bin: None,
            offline: true,
            include_org_catalog: true,
        },
        out_dir: out_dir.clone(),
        cairn_changes_out: None,
        max_cairn_proposals: 0,
    };
    let summary = run_reconcile(&opts).expect("sprint 7-9 reconcile succeeds");
    assert_eq!(summary.vault_notes_count, 7);
    assert!(summary.egraph_saturated_cleanly);
    // R1 -> R2 and N1 -> N2 supersessions resolved!
    assert!(
        summary.resolved_supersessions_count >= 2,
        "expected >= 2 resolved supersessions (R1->R2 & N1->N2), got {}",
        summary.resolved_supersessions_count
    );
    assert!(summary.retracted_transitive_count >= 4);

    let extracted_terms: Vec<String> = summary
        .top_hybrids
        .iter()
        .map(|h| h.extracted_sexpr.clone())
        .collect();
    for needle in [
        "cluster_6144_o1_rwkv7_swarm",
        "certified_rust_to_noble_lowered_vm",
        "noble_egglog3_ngraph_cert3_dag_opt",
        "hard_frontier_inkling_diff_repair_stack",
        "z11_r2_monotone_hardpin_rsi_stack",
    ] {
        assert!(
            extracted_terms.iter().any(|t| t.contains(needle)),
            "missing extracted term containing {needle}"
        );
    }

    for fname in [
        "RECONCILIATION_AND_HYPOTHESES.json",
        "HYPOTHESES.md",
        "datalog_facts.dl",
        "egglog_rules.egg",
        "COMPLETE",
    ] {
        let content = fs::read_to_string(out_dir.join(fname)).expect(fname);
        assert_no_host_paths(&content, fname).expect("zero host paths");
    }

    let _ = fs::remove_dir_all(&root);
}
