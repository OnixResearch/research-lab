#![forbid(unsafe_code)]

use research_lab::json::parse_json;
use research_lab::rsi_gate::{
    assert_publication_hygiene, verify_verdict_receipt_seal, RsiGatePolicy, RsiVerdict,
};
use research_lab::rsi_publish::{run_gate_rsi_campaign, GateRsiCampaignOptions};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("research_lab_rsi_gate_{tag}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn sha(ch: char) -> String {
    std::iter::repeat_n(ch, 64).collect()
}

fn sample_campaign_json(lockbox_section: &str, overrides: &[(&str, &str)]) -> String {
    let mut s = format!(
        r#"{{
  "campaign_id": "nemotron35-phase3-20261203",
  "wave_id": "wave-p3-fork-rsi",
  "regime": "sleep_consolidation",
  "scope_qualifier": "Dual-Spark Nemotron-3.5-Lightning forked-clone noble-ssa/0 RSI",
  "target_provenance": "Pure binary noble-ssa/0 verifier self-discoveries (teacher_calls = 0)",
  "commit_sha": "deadbeef1234",
  "updated_date": "2026-12-03",
  "teacher_calls": 0,
  "alpha_budget": {{
    "existing_campaign_alpha_spent": 0.0,
    "wave_alpha_budget": 0.05,
    "wave_alpha_spent": 0.025,
    "remaining_alpha": 0.025
  }},
  "harness_health": {{
    "positive_control_pass_rate": 1.0,
    "think_truncation_rate": 0.0,
    "answer_truncation_rate": 0.01,
    "distinct_output_ratio": 0.96,
    "unified_stage_caps_verified": true,
    "in_repo_verifier_verified": true,
    "exact_redteam_error_codes_verified": true,
    "zero_split_overlap_verified": true
  }},
  "dev_calibration": {{
    "rule_kill_passed": 3,
    "rule_kill_total": 48,
    "baseline_dev_passed": 20,
    "baseline_dev_total": 48
  }},
  "g0_star": {{
    "label": "G0*",
    "checkpoint_sha256": "{g0}",
    "process_pid": 1001,
    "dev_guard_passed": 20,
    "dev_guard_total": 48,
    "eval_confirm_passed": 26,
    "eval_confirm_total": 64,
    "oof_36": {{ "passed": 36, "total": 36, "gross_losses": 0 }},
    "optimizer_updates": 0
  }},
  "g1": {{
    "arm": {{
      "label": "G1",
      "checkpoint_sha256": "{g1}",
      "process_pid": 2002,
      "dev_guard_passed": 28,
      "dev_guard_total": 48,
      "eval_confirm_passed": 36,
      "eval_confirm_total": 64,
      "oof_36": {{ "passed": 36, "total": 36, "gross_losses": 0 }},
      "optimizer_updates": 24
    }},
    "parent_sha256": "{g0}",
    "reloaded_in_fresh_process": true,
    "vs_parent_dev_guard": {{ "n10_wins": 9, "n01_losses": 1 }},
    "vs_g0_eval_confirm": {{ "n10_wins": 11, "n01_losses": 1 }},
    "vs_parent_eval_confirm": null
  }},
  "g2": {{
    "arm": {{
      "label": "G2",
      "checkpoint_sha256": "{g2}",
      "process_pid": 3003,
      "dev_guard_passed": 34,
      "dev_guard_total": 48,
      "eval_confirm_passed": 44,
      "eval_confirm_total": 64,
      "oof_36": {{ "passed": 36, "total": 36, "gross_losses": 0 }},
      "optimizer_updates": 24
    }},
    "parent_sha256": "{g1}",
    "reloaded_in_fresh_process": true,
    "vs_parent_dev_guard": {{ "n10_wins": 7, "n01_losses": 1 }},
    "vs_g0_eval_confirm": {{ "n10_wins": 19, "n01_losses": 1 }},
    "vs_parent_eval_confirm": {{ "n10_wins": 9, "n01_losses": 1 }}
  }},
  "frozen_g0_fork": {{
    "arm": {{
      "label": "frozen_G0_fork",
      "checkpoint_sha256": "{fr}",
      "process_pid": 4004,
      "dev_guard_passed": 27,
      "dev_guard_total": 48,
      "eval_confirm_passed": 35,
      "eval_confirm_total": 64,
      "oof_36": {{ "passed": 36, "total": 36, "gross_losses": 0 }},
      "optimizer_updates": 48
    }},
    "matched_total_budget_verified": true,
    "candidate_vs_control_eval_confirm": {{ "n10_wins": 10, "n01_losses": 1 }}
  }},
  "placebo_fork": {{
    "arm": {{
      "label": "placebo_fork",
      "checkpoint_sha256": "{pl}",
      "process_pid": 5005,
      "dev_guard_passed": 18,
      "dev_guard_total": 48,
      "eval_confirm_passed": 22,
      "eval_confirm_total": 64,
      "oof_36": {{ "passed": 36, "total": 36, "gross_losses": 0 }},
      "optimizer_updates": 48
    }},
    "matched_total_budget_verified": true,
    "candidate_vs_control_eval_confirm": {{ "n10_wins": 23, "n01_losses": 1 }}
  }},
  "external_lockbox": {lockbox_section},
  "ledger_status": {{
    "prior_campaign_id": "beyond-rules-20261122",
    "prior_campaign_status": "ACTIVE",
    "prior_latest_decision": "ADVANCE",
    "no_advance_streak": 0,
    "no_advance_limit": 5
  }},
  "artifact_digests": [
    {{
      "rel_path": "data/evidence/nemotron_rsi_phase3/gen2_receipt.json",
      "sha256": "{art}"
    }}
  ]
}}"#,
        g0 = sha('0'),
        g1 = sha('1'),
        g2 = sha('2'),
        fr = sha('f'),
        pl = sha('e'),
        art = sha('b'),
    );
    for (from, to) in overrides {
        s = s.replace(from, to);
    }
    s
}

#[test]
fn gate_rsi_campaign_all_four_verdicts_determinism_and_tamper_detection() {
    let root = temp_dir("verdicts");

    // 1. ReadyForExternalLockbox (no lockbox yet)
    let ready_in = root.join("ready.json");
    fs::write(&ready_in, sample_campaign_json("null", &[])).unwrap();
    let out_ready_1 = root.join("out_ready_1");
    let out_ready_2 = root.join("out_ready_2");
    let s1 = run_gate_rsi_campaign(&GateRsiCampaignOptions {
        input_path: ready_in.clone(),
        out_dir: out_ready_1.clone(),
        policy: RsiGatePolicy::default(),
    })
    .expect("ready run 1");
    let s2 = run_gate_rsi_campaign(&GateRsiCampaignOptions {
        input_path: ready_in.clone(),
        out_dir: out_ready_2.clone(),
        policy: RsiGatePolicy::default(),
    })
    .expect("ready run 2");

    assert_eq!(s1.verdict.verdict, RsiVerdict::ReadyForExternalLockbox);
    assert!(s1.complete_written);
    assert!(out_ready_1.join("COMPLETE").is_file());
    assert_eq!(s1.receipt_sha256, s2.receipt_sha256);
    for fname in [
        "gate_verdict.json",
        "plain_english_report.md",
        "vault_note.adoc",
        "COMPLETE",
    ] {
        assert_eq!(
            fs::read(out_ready_1.join(fname)).unwrap(),
            fs::read(out_ready_2.join(fname)).unwrap(),
            "bit-exact determinism failed for {fname}"
        );
        let text = fs::read_to_string(out_ready_1.join(fname)).unwrap();
        assert_publication_hygiene(&text, fname).expect("zero host paths");
    }

    // Refuses to overwrite non-empty output dir
    assert!(run_gate_rsi_campaign(&GateRsiCampaignOptions {
        input_path: ready_in,
        out_dir: out_ready_1.clone(),
        policy: RsiGatePolicy::default(),
    })
    .is_err());

    // 2. WeightRsiConfirmed (blind single-use external lockbox passed AND 2nd replay refused)
    let lb_confirmed = format!(
        r#"{{
    "lockbox_id": "envlab-noble-ssa0-lockbox-v1",
    "seed_domain": "envlab_noble_ssa0_lockbox_v1",
    "expected_stripped_empty": true,
    "single_use_second_replay_refused": true,
    "aggregate_only_verified": true,
    "baseline_passed": 14,
    "candidate_passed": 24,
    "total": 32,
    "candidate_vs_baseline": {{ "n10_wins": 11, "n01_losses": 1 }},
    "environment_lab_passed": true,
    "environment_lab_decision": "ADVANCE_BLIND_LOCKBOX",
    "receipt_sha256": "{}"
  }}"#,
        sha('a')
    );
    let conf_in = root.join("confirmed.json");
    fs::write(&conf_in, sample_campaign_json(&lb_confirmed, &[])).unwrap();
    let out_conf = root.join("out_confirmed");
    let sconf = run_gate_rsi_campaign(&GateRsiCampaignOptions {
        input_path: conf_in,
        out_dir: out_conf.clone(),
        policy: RsiGatePolicy::default(),
    })
    .expect("confirmed run");
    assert_eq!(sconf.verdict.verdict, RsiVerdict::WeightRsiConfirmed);
    assert!(sconf.verdict.external_lockbox_confirmed);
    assert!(sconf.complete_written);

    let verdict_raw = fs::read_to_string(out_conf.join("gate_verdict.json")).unwrap();
    assert!(verify_verdict_receipt_seal(&verdict_raw).unwrap());
    let parsed = parse_json(&verdict_raw).unwrap();
    assert_eq!(
        parsed.get("verdict").and_then(|v| v.as_str()),
        Some("WEIGHT_RSI_CONFIRMED")
    );

    // 3. HoldStayDev when lockbox passed but 2nd replay NOT refused
    let lb_no_replay = lb_confirmed.replace(
        "\"single_use_second_replay_refused\": true",
        "\"single_use_second_replay_refused\": false",
    );
    let hold_in = root.join("hold_replay.json");
    fs::write(&hold_in, sample_campaign_json(&lb_no_replay, &[])).unwrap();
    let out_hold = root.join("out_hold");
    let shold = run_gate_rsi_campaign(&GateRsiCampaignOptions {
        input_path: hold_in,
        out_dir: out_hold.clone(),
        policy: RsiGatePolicy::default(),
    })
    .expect("hold run");
    assert_eq!(shold.verdict.verdict, RsiVerdict::HoldStayDev);
    assert!(!shold.verdict.external_lockbox_confirmed);
    assert!(shold.complete_written);

    // 4. VoidHarnessDefect omits COMPLETE marker
    let void_in = root.join("void_rule_kill.json");
    fs::write(
        &void_in,
        sample_campaign_json(
            &lb_confirmed,
            &[("\"rule_kill_passed\": 3", "\"rule_kill_passed\": 20")],
        ),
    )
    .unwrap();
    let out_void = root.join("out_void");
    let svoid = run_gate_rsi_campaign(&GateRsiCampaignOptions {
        input_path: void_in,
        out_dir: out_void.clone(),
        policy: RsiGatePolicy::default(),
    })
    .expect("void run");
    assert_eq!(svoid.verdict.verdict, RsiVerdict::VoidHarnessDefect);
    assert!(!svoid.complete_written);
    assert!(!out_void.join("COMPLETE").is_file());
    assert!(out_void.join("gate_verdict.json").is_file());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cli_gate_render_and_verify_subcommands_end_to_end() {
    let bin = env!("CARGO_BIN_EXE_research-lab");
    let root = temp_dir("cli_e2e");

    let lb_confirmed = format!(
        r#"{{
    "lockbox_id": "envlab-noble-ssa0-lockbox-v1",
    "seed_domain": "envlab_noble_ssa0_lockbox_v1",
    "expected_stripped_empty": true,
    "single_use_second_replay_refused": true,
    "aggregate_only_verified": true,
    "baseline_passed": 14,
    "candidate_passed": 24,
    "total": 32,
    "candidate_vs_baseline": {{ "n10_wins": 11, "n01_losses": 1 }},
    "environment_lab_passed": true,
    "environment_lab_decision": "ADVANCE_BLIND_LOCKBOX",
    "receipt_sha256": "{}"
  }}"#,
        sha('c')
    );
    let in_path = root.join("campaign.json");
    fs::write(&in_path, sample_campaign_json(&lb_confirmed, &[])).unwrap();

    let out_dir = root.join("cli_out");
    let out = Command::new(bin)
        .args([
            "gate-rsi-campaign",
            "--input",
            in_path.to_str().unwrap(),
            "--out",
            out_dir.to_str().unwrap(),
            "--print-verdict-only",
        ])
        .output()
        .expect("run gate-rsi-campaign");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "WEIGHT_RSI_CONFIRMED"
    );

    // verify-rsi-receipt passes on sealed verdict
    let receipt_path = out_dir.join("gate_verdict.json");
    let ver_ok = Command::new(bin)
        .args([
            "verify-rsi-receipt",
            "--receipt",
            receipt_path.to_str().unwrap(),
        ])
        .output()
        .expect("run verify-rsi-receipt");
    assert!(ver_ok.status.success());

    // Tampered receipt fails verify-rsi-receipt!
    let tampered_path = root.join("tampered.json");
    let tampered_raw = fs::read_to_string(&receipt_path)
        .unwrap()
        .replace("WEIGHT_RSI_CONFIRMED", "HOLD_STAY_DEV");
    fs::write(&tampered_path, tampered_raw).unwrap();
    let ver_bad = Command::new(bin)
        .args([
            "verify-rsi-receipt",
            "--receipt",
            tampered_path.to_str().unwrap(),
        ])
        .output()
        .expect("run verify tampered");
    assert!(!ver_bad.status.success());

    // render-rsi-report emits AsciiDoc vault note cleanly
    let render = Command::new(bin)
        .args([
            "render-rsi-report",
            "--input",
            in_path.to_str().unwrap(),
            "--format",
            "asciidoc",
        ])
        .output()
        .expect("run render-rsi-report");
    assert!(render.status.success());
    let adoc = String::from_utf8_lossy(&render.stdout);
    assert!(adoc.contains("= Vault Note: wave-p3-fork-rsi"));
    assert!(adoc.contains(":verdict: WEIGHT_RSI_CONFIRMED"));

    let _ = fs::remove_dir_all(&root);
}
