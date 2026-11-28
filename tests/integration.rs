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
