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
            include_org_catalog: true,
        },
        out_dir: out1.clone(),
        cairn_changes_out: Some(cairn_out.clone()),
        max_cairn_proposals: 3,
    };
    let s1 = run_reconcile(&opts1).expect("run 1 succeeds");

    assert_eq!(s1.vault_notes_count, 4);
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
