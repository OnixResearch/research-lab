//! Deterministic Multi-Vault & Cross-Lab Ingestion Engine.
//!
//! Strictly read-only over all inspected sibling repositories and optional live `mneme`
//! workspaces. Preserves explicit evidence classes (`vault_note`, `measured_evidence`,
//! `mneme_workspace`, `local_repo_inspection`, `org_repo_capability_catalog`) per
//! `docs/experiment-protocol.md` and enforces zero host-local paths in all emitted facts.

use crate::datalog::Database;
use crate::json::{parse_json, JsonValue};
use crate::mneme_bridge::{
    ingest_bridge_into_datalog, MnemeBridgeReport, MnemeCliBridge, PROVENANCE_CROSS_REPO_DATALOG,
};
use crate::sha256::sha256_hex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceClass {
    VaultNote,
    MeasuredEvidence,
    MnemeWorkspace,
    LocalRepoInspection,
    OrgRepoCapabilityCatalog,
}

impl EvidenceClass {
    pub fn as_str(&self) -> &'static str {
        match self {
            EvidenceClass::VaultNote => "vault_note",
            EvidenceClass::MeasuredEvidence => "measured_evidence",
            EvidenceClass::MnemeWorkspace => "mneme_workspace",
            EvidenceClass::LocalRepoInspection => "local_repo_inspection",
            EvidenceClass::OrgRepoCapabilityCatalog => "org_repo_capability_catalog",
        }
    }
}

#[derive(Debug, Clone)]
pub struct VaultNoteSummary {
    pub rel_path: String,
    pub sha256: String,
    pub byte_len: usize,
    pub title: String,
    pub scope: Option<String>,
    pub campaign: Option<String>,
    pub updated: Option<String>,
    pub tags: Vec<String>,
    pub verdicts: Vec<String>,
    pub papers: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct SiblingEvidenceSummary {
    pub lab: String,
    pub rel_path: String,
    pub sha256: String,
    pub evidence_class: EvidenceClass,
    pub kind: String,
    pub summary: String,
}

#[derive(Debug, Clone)]
pub struct MnemeWorkspaceInfo {
    pub mode: String,
    pub revision: Option<String>,
    pub manifest_digest: Option<String>,
    pub record_count: Option<i64>,
    pub blob_count: Option<i64>,
    pub sequence: Option<i64>,
    pub working_doc_count: usize,
}

#[derive(Debug, Clone)]
pub struct IngestResult {
    pub vault_notes: Vec<VaultNoteSummary>,
    pub sibling_evidence: Vec<SiblingEvidenceSummary>,
    pub mneme: MnemeWorkspaceInfo,
    pub mneme_bridge: MnemeBridgeReport,
    pub edb: Database,
    pub active_capabilities: BTreeSet<String>,
    pub mechanism_evidence_class: BTreeMap<String, String>,
    pub lab_artifact_counts: BTreeMap<String, usize>,
}

#[derive(Debug, Clone)]
pub struct IngestConfig {
    pub rsi_lab_dir: PathBuf,
    pub onix_root_dir: PathBuf,
    pub mneme_workspace_dir: Option<PathBuf>,
    pub mneme_snapshot_file: Option<PathBuf>,
    pub mneme_scope: Option<String>,
    pub mneme_at: Option<String>,
    pub mneme_bin: Option<PathBuf>,
    pub offline: bool,
    pub include_org_catalog: bool,
}

/// Fail-closed check ensuring zero host-local paths ever leak into serialized output.
pub fn assert_no_host_paths(text: &str, context: &str) -> Result<(), String> {
    for forbidden in ["/home/", "/Users/", "/root/", "/nix/store/"] {
        if text.contains(forbidden) {
            return Err(format!(
                "host-local path prefix `{forbidden}` detected in `{context}`"
            ));
        }
    }
    Ok(())
}

/// Ingest all committed `rsi-lab/docs/vault/*.adoc` notes, sibling Onix lab retained evidence,
/// optional read-only Mneme workspace metadata, and explicitly separated org capability links.
pub fn ingest_all(cfg: &IngestConfig) -> Result<IngestResult, String> {
    let mut db = Database::new();
    let mut active_capabilities = BTreeSet::new();
    let mut mechanism_evidence_class = BTreeMap::new();
    let mut lab_artifact_counts = BTreeMap::new();

    // 1. Ingest committed rsi-lab vault notes (`docs/vault/*.adoc`)
    let vault_notes = ingest_rsi_vault(
        &cfg.rsi_lab_dir,
        &mut db,
        &mut active_capabilities,
        &mut mechanism_evidence_class,
    )?;
    lab_artifact_counts.insert("rsi-lab".to_string(), vault_notes.len());

    // 2. Query live Mneme CLI backend bridge (or pre-captured snapshot / clean `--offline` fallback)
    let mneme_bridge = ingest_mneme_bridge(cfg, &mut db);
    let mneme = MnemeWorkspaceInfo {
        mode: mneme_bridge.mode.clone(),
        revision: mneme_bridge.revision.clone(),
        manifest_digest: mneme_bridge.manifest_digest.clone(),
        record_count: mneme_bridge.record_count,
        blob_count: mneme_bridge.blob_count,
        sequence: mneme_bridge.sequence,
        working_doc_count: mneme_bridge.working_doc_count,
    };

    // 3. Ingest retained sibling-lab evidence & local repo headers under `--onix-root`
    let mut sibling_evidence = Vec::new();
    ingest_environment_lab(
        &cfg.onix_root_dir,
        &mut sibling_evidence,
        &mut db,
        &mut active_capabilities,
        &mut mechanism_evidence_class,
        &mut lab_artifact_counts,
    );
    ingest_memory_lab(
        &cfg.onix_root_dir,
        &mut sibling_evidence,
        &mut db,
        &mut active_capabilities,
        &mut mechanism_evidence_class,
        &mut lab_artifact_counts,
    );
    ingest_data_lab(
        &cfg.onix_root_dir,
        &mut sibling_evidence,
        &mut db,
        &mut active_capabilities,
        &mut mechanism_evidence_class,
        &mut lab_artifact_counts,
    );
    ingest_inference_lab(
        &cfg.onix_root_dir,
        &mut sibling_evidence,
        &mut db,
        &mut active_capabilities,
        &mut mechanism_evidence_class,
        &mut lab_artifact_counts,
    );
    ingest_systems_lab(
        &cfg.onix_root_dir,
        &mut sibling_evidence,
        &mut db,
        &mut active_capabilities,
        &mut mechanism_evidence_class,
        &mut lab_artifact_counts,
    );
    ingest_campaign_repo(
        &cfg.onix_root_dir,
        &mut sibling_evidence,
        &mut db,
        &mut active_capabilities,
        &mut mechanism_evidence_class,
        &mut lab_artifact_counts,
    );
    ingest_local_sibling_readmes(
        &cfg.onix_root_dir,
        &mut sibling_evidence,
        &mut db,
        &mut active_capabilities,
        &mut mechanism_evidence_class,
        &mut lab_artifact_counts,
    );

    // 4. Explicitly separated org repo capability catalog (never treated as measured evidence)
    if cfg.include_org_catalog {
        ingest_org_repo_catalog(
            &mut sibling_evidence,
            &mut db,
            &mut active_capabilities,
            &mut mechanism_evidence_class,
        );
    }

    // Cross-vault supersession links grounded in observed facts
    wire_cross_vault_links(&mut db);

    // Explicitly attribute cross-repo claims that did not originate from live Mneme CLI.
    let existing_claims = db.relation_vec("claim");
    let mneme_attributed: BTreeSet<String> = db
        .relation_vec("claim_provenance")
        .into_iter()
        .filter_map(|t| t.into_iter().next())
        .collect();
    for tuple in existing_claims {
        if let Some(cid) = tuple.first() {
            if !mneme_attributed.contains(cid) {
                db.insert_strs("claim_provenance", &[cid, PROVENANCE_CROSS_REPO_DATALOG]);
            }
        }
    }

    sibling_evidence.sort_by(|a, b| a.lab.cmp(&b.lab).then_with(|| a.rel_path.cmp(&b.rel_path)));

    Ok(IngestResult {
        vault_notes,
        sibling_evidence,
        mneme,
        mneme_bridge,
        edb: db,
        active_capabilities,
        mechanism_evidence_class,
        lab_artifact_counts,
    })
}

fn ingest_rsi_vault(
    rsi_lab_dir: &Path,
    db: &mut Database,
    caps: &mut BTreeSet<String>,
    mech_class: &mut BTreeMap<String, String>,
) -> Result<Vec<VaultNoteSummary>, String> {
    let vault_dir = rsi_lab_dir.join("docs").join("vault");
    if !vault_dir.is_dir() {
        return Err(
            "rsi-lab vault directory not found (`docs/vault` missing under supplied --rsi-lab)"
                .to_string(),
        );
    }

    let mut files: Vec<PathBuf> = fs::read_dir(&vault_dir)
        .map_err(|e| format!("failed reading rsi-lab vault dir: {e}"))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("adoc"))
        .collect();
    files.sort();

    let mut notes = Vec::new();
    for path in files {
        let fname = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| "non-utf8 vault filename".to_string())?;
        let rel_path = format!("rsi-lab/docs/vault/{fname}");
        let bytes = fs::read(&path).map_err(|e| format!("failed reading {rel_path}: {e}"))?;
        let sha256 = sha256_hex(&bytes);
        let text = String::from_utf8_lossy(&bytes);

        let title = text
            .lines()
            .find(|l| l.starts_with("= "))
            .map(|l| l.trim_start_matches("= ").trim().to_string())
            .unwrap_or_else(|| fname.to_string());
        let scope = extract_adoc_attr(&text, ":scope:");
        let campaign = extract_adoc_attr(&text, ":campaign:");
        let updated = extract_adoc_attr(&text, ":updated:");
        let tags: Vec<String> = extract_adoc_attr(&text, ":tags:")
            .map(|s| {
                s.split(',')
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let verdicts = extract_verdict_tokens(&text);
        let papers = extract_arxiv_ids(&text);

        let doc_id = fname.trim_end_matches(".adoc").to_string();
        db.insert_strs(
            "vault_document",
            &[&doc_id, "rsi-lab", &rel_path, &sha256[..16]],
        );
        for p in &papers {
            db.insert_strs("paper_citation", &[&doc_id, p, &rel_path]);
        }

        // Grounded claim, failure mode, mechanism, and retraction extraction directly from text
        extract_rsi_note_facts(&doc_id, &rel_path, &text, &verdicts, db, caps, mech_class);

        notes.push(VaultNoteSummary {
            rel_path,
            sha256,
            byte_len: bytes.len(),
            title,
            scope,
            campaign,
            updated,
            tags,
            verdicts,
            papers,
        });
    }

    Ok(notes)
}

fn extract_rsi_note_facts(
    doc_id: &str,
    rel_path: &str,
    text: &str,
    verdicts: &[String],
    db: &mut Database,
    caps: &mut BTreeSet<String>,
    mech_class: &mut BTreeMap<String, String>,
) {
    let lower = text.to_lowercase();

    // Parse campaign ledger table if present in overview note.
    if doc_id.starts_with("00-") {
        for line in text.lines() {
            if line.starts_with("| `") && line.contains(" | ") {
                let cols: Vec<&str> = line.split('|').map(str::trim).collect();
                if cols.len() >= 4 {
                    let camp = cols[1].trim_matches('`');
                    let status = cols[2].trim_matches('`');
                    if camp.contains("-2026") {
                        let polarity = if status == "CLOSED" {
                            "negative"
                        } else {
                            "positive"
                        };
                        let cid = format!("campaign_{camp}");
                        db.insert_strs(
                            "claim",
                            &[&cid, "rsi-lab", camp, status, polarity, rel_path],
                        );
                        if status == "CLOSED" {
                            db.insert_strs("retracted", &[&cid]);
                        }
                    }
                }
            }
        }
    }

    // Specific verified claims & verdicts grounded in exact tokens present in each note.
    if verdicts
        .iter()
        .any(|v| v == "HOLD_FOR_BUNDLE_HYGIENE_AND_SEALED_RUNTIME_EVAL")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_v_bundle_hygiene_hold",
                "rsi-lab",
                "continual_multitask_r2_packaging_hygiene",
                "HOLD_FOR_BUNDLE_HYGIENE_AND_SEALED_RUNTIME_EVAL",
                "negative",
                rel_path,
            ],
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "stale_bundle_packaging_hygiene",
                "evidence_ir",
                rel_path,
            ],
        );
    }
    if verdicts
        .iter()
        .any(|v| v == "PASS_P1_PACKAGING_HYGIENE_RESOLVED")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_x2_bundle_hygiene_pass",
                "rsi-lab",
                "continual_multitask_r2_packaging_hygiene",
                "PASS_P1_PACKAGING_HYGIENE_RESOLVED",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "superseded_by",
            &[
                "rsi_wave_v_bundle_hygiene_hold",
                "rsi_wave_x2_bundle_hygiene_pass",
            ],
        );
    }
    if verdicts.iter().any(|v| v == "ADVANCE_BLIND_LOCKBOX") && !doc_id.starts_with("00-") {
        let cid = format!("claim_{doc_id}_blind_lockbox");
        let topic = if lower.contains("latent-multihop-lockbox-v2") || lower.contains("wave z10") {
            "latent_multihop_blind_lockbox_v2"
        } else if lower.contains("latent-multihop-lockbox") || lower.contains("wave z7") {
            "latent_multihop_blind_lockbox"
        } else if lower.contains("zero-chk-sym-lockbox-v6") || lower.contains("wave e4b") {
            "egglog_zero_check_blind_lockbox_v6"
        } else if lower.contains("zero-chk-sym-lockbox-v4") || lower.contains("wave e1") {
            "egglog_zero_check_blind_lockbox_v4"
        } else if lower.contains("tts-gen5-lockbox") || lower.contains("wave w") {
            "tts_gen5_blind_lockbox"
        } else {
            "rwkv7_walls_blind_lockbox"
        };
        db.insert_strs(
            "claim",
            &[
                &cid,
                "rsi-lab",
                topic,
                "ADVANCE_BLIND_LOCKBOX",
                "positive",
                rel_path,
            ],
        );
        caps.insert("cap:blind_lockbox".to_string());
    }
    if verdicts
        .iter()
        .any(|v| v == "GO_ALL_FOUR_WALLS_VERIFIED_ON_RWKV7")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_s_rwkv7_four_walls",
                "rsi-lab",
                "rwkv7_all_four_walls",
                "GO_ALL_FOUR_WALLS_VERIFIED_ON_RWKV7",
                "positive",
                rel_path,
            ],
        );
        caps.insert("cap:loop_horizon".to_string());
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "looped_rwkv7_delta_block",
                "loop_horizon",
                rel_path,
            ],
        );
        mech_class.insert(
            "looped_rwkv7_delta_block".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
    }
    if verdicts
        .iter()
        .any(|v| v == "GO_GEN5_TTS_PROGRAM_SYNTHESIS_VERIFIED")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_v_tts_gen5",
                "rsi-lab",
                "tts_program_synthesis_gen5",
                "GO_GEN5_TTS_PROGRAM_SYNTHESIS_VERIFIED",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "sandboxed_tts_skill_vm",
                "formal_verification",
                rel_path,
            ],
        );
        mech_class.insert(
            "sandboxed_tts_skill_vm".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        caps.insert("cap:sleep_consolidation".to_string());
    }
    if verdicts
        .iter()
        .any(|v| v == "GO_INKLING2_MINI_LIVE_GB10_VERIFIED")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_x3a_inkling2_bringup",
                "rsi-lab",
                "inkling2_mini_gb10_parity",
                "GO_INKLING2_MINI_LIVE_GB10_VERIFIED",
                "positive",
                rel_path,
            ],
        );
    }
    if verdicts.iter().any(|v| v == "GO_GROWING_BT_ORACLE_GATED") {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_r_growing_bt",
                "rsi-lab",
                "growing_behavior_tree_harness",
                "GO_GROWING_BT_ORACLE_GATED",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "growing_behavior_tree",
                "capability_sandbox",
                rel_path,
            ],
        );
        mech_class.insert(
            "growing_behavior_tree".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
    }
    if verdicts.iter().any(|v| v == "RUST_DSL_OUTPERFORMED_LISP") {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_x1_rust_dsl_over_lisp",
                "rsi-lab",
                "synthesis_grammar_syntax_prior",
                "RUST_DSL_OUTPERFORMED_LISP",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "linear_rnn_sexpr_paren_depth_collapse",
                "typed_interchange",
                rel_path,
            ],
        );
        db.insert_strs("retracted", &["unguarded_sexpr_synthesis_on_1p5b_rwkv7"]);
    }
    if verdicts
        .iter()
        .any(|v| v == "GO_TRIAD_INKLING2_RAW_LEAP_AND_GEN5_TTS_UNIVERSAL_100PCT")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_x3b_triad_tts_universal",
                "rsi-lab",
                "triad_gen5_tts_universal",
                "GO_TRIAD_INKLING2_RAW_LEAP_AND_GEN5_TTS_UNIVERSAL_100PCT",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "over_thinking_token_budget_truncation",
                "bounded_frontier",
                rel_path,
            ],
        );
    }

    // Beyond-rules campaign claim (links to data-lab split-audit cross-lab contradiction check)
    if doc_id.starts_with("01-") && lower.contains("beyond-rules-20261122") {
        db.insert_strs(
            "claim",
            &[
                "rsi_beyond_rules_gen2_advance",
                "rsi-lab",
                "beyond_rules_r1_split_hygiene",
                "ADVANCE",
                "positive",
                rel_path,
            ],
        );
    }

    // Grounded negative results & failure modes directly documented in vault notes.
    if lower.contains("harbor_shape") && (lower.contains("stop") || lower.contains("closed")) {
        db.insert_strs("retracted", &["harbor_shape_policy_line"]);
        db.insert_strs(
            "claim",
            &[
                "legacy_harbor_shape_r13_projection",
                "rsi-lab",
                "harbor_shape_policy_line",
                "SUPERSEDED_BY_PURE_BINARY",
                "negative",
                rel_path,
            ],
        );
        db.insert_strs(
            "depends_on",
            &[
                "legacy_harbor_shape_r13_projection",
                "harbor_shape_policy_line",
            ],
        );
    }
    if lower.contains("r2b") && lower.contains("overwrite") {
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "r2b_in_place_weight_overwrite",
                "retractable_state",
                rel_path,
            ],
        );
        db.insert_strs("retracted", &["r2b_in_place_overwrite_recipe"]);
    }
    if lower.contains("collateral") && lower.contains("flip") {
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "collateral_solo_flips_on_update",
                "retractable_state",
                rel_path,
            ],
        );
    }
    if lower.contains("sft") && (lower.contains("harmful") || lower.contains("plasticity")) {
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "naive_sft_plasticity_damage",
                "split_quarantine",
                rel_path,
            ],
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "naive_sft_plasticity_damage",
                "sleep_consolidation",
                rel_path,
            ],
        );
    }
    if lower.contains("fixed-depth") && (lower.contains("collaps") || lower.contains("length")) {
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "fixed_depth_horizon_collapse",
                "loop_horizon",
                rel_path,
            ],
        );
    }
    if lower.contains("schema collision") || lower.contains("unguarded_schema_reuse") {
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "unguarded_skill_schema_collision",
                "formal_verification",
                rel_path,
            ],
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "unguarded_skill_schema_collision",
                "structural_refactoring",
                rel_path,
            ],
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "unguarded_skill_schema_collision",
                "typed_interchange",
                rel_path,
            ],
        );
        db.insert_strs("retracted", &["unguarded_schema_reuse_policy"]);
    }
    if lower.contains("self-assign") || lower.contains("clobber") {
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "bytecode_self_assign_register_clobber",
                "formal_verification",
                rel_path,
            ],
        );
    }
    if lower.contains("dark-room") || lower.contains("dark_room") {
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "dark_room_infinite_foraging_loop",
                "bounded_frontier",
                rel_path,
            ],
        );
    }
    if lower.contains("fast-weight") && lower.contains("retract") {
        db.insert_strs(
            "claim",
            &[
                "rsi_fast_weight_plasticity_gain",
                "rsi-lab",
                "fast_weight_in_place_retraction_safety",
                "FAST_WEIGHT_PLASTICITY_OBSERVED",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "fast_weight_in_place_retraction_leak",
                "retractable_state",
                rel_path,
            ],
        );
    }
    if lower.contains("3-spark") || lower.contains("spark-a0a0") {
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "multi_spark_latent_state_sync_gap",
                "state_exchange",
                rel_path,
            ],
        );
    }
    if lower.contains("write-path firewall") || lower.contains("autonomous-loop") {
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "self_modifying_loop_sandbox_boundary",
                "capability_sandbox",
                rel_path,
            ],
        );
    }
    if lower.contains("zero_anchor") || lower.contains("self-repair") {
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "zero_anchor_weight_self_repair",
                "retractable_state",
                rel_path,
            ],
        );
        mech_class.insert(
            "zero_anchor_weight_self_repair".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
    }
    if lower.contains("mneme") && lower.contains("retract") {
        caps.insert("cap:retractable_state".to_string());
    }

    // Vault Note 26 — Wave Z2 (drift-subtracted latent comms) & Waves X3-d / X3-e (zero-check dual-language differential repair)
    if verdicts
        .iter()
        .any(|v| v == "LATENT_INTERFERENCE_NO_SIGNIFICANT_TRANSFER_OVER_SOLO")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_z2_drift_sub_latent_negative",
                "rsi-lab",
                "frozen_rwkv7_training_free_latent_transfer",
                "LATENT_INTERFERENCE_NO_SIGNIFICANT_TRANSFER_OVER_SOLO",
                "negative",
                rel_path,
            ],
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "frozen_backbone_latent_interference",
                "discrete_swarm_comms",
                rel_path,
            ],
        );
        db.insert_strs(
            "retracted",
            &["training_free_rwkv7_wkv_state_splicing_comms"],
        );
    }
    if verdicts
        .iter()
        .any(|v| v == "GO_ZERO_CHK_DUAL_LANG_VERIFIED_SUITE_SATURATED_FOR_INKLING2")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_x3d_zero_chk_dual_lang",
                "rsi-lab",
                "zero_check_dual_lang_consensus",
                "GO_ZERO_CHK_DUAL_LANG_VERIFIED_SUITE_SATURATED_FOR_INKLING2",
                "positive",
                rel_path,
            ],
        );
        caps.insert("cap:zero_check_self_verify".to_string());
    }
    if verdicts
        .iter()
        .any(|v| v == "LIVE_DIFF_REPAIR_VERIFIED_100PCT_PRECISION_WITH_ASYMMETRIC_LISP_RECALL_LOSS")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_x3e_live_diff_repair_100pct_precision",
                "rsi-lab",
                "zero_check_differential_repair_precision",
                "LIVE_DIFF_REPAIR_VERIFIED_100PCT_PRECISION_WITH_ASYMMETRIC_LISP_RECALL_LOSS",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "symmetric_dual_dsl_counterexample_repair",
                "zero_check_self_verify",
                rel_path,
            ],
        );
        mech_class.insert(
            "symmetric_dual_dsl_counterexample_repair".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "asymmetric_secondary_dsl_compile_recall_loss",
                "typed_interchange",
                rel_path,
            ],
        );
        caps.insert("cap:zero_check_self_verify".to_string());
    }

    // Vault Note 27 — Wave Y5 + Y1 (exact 0.0-drift 24L -> 26L sparse-expert growth & nullspace sleep consolidation)
    if verdicts
        .iter()
        .any(|v| v == "GROWTH_EXACT_ZERO_DRIFT_AND_SLEEP_CONSOLIDATION_IMPROVED_SYNTHESIS_AND_NLL")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_y5_y1_zero_drift_grow_and_sleep",
                "rsi-lab",
                "zero_drift_parameter_growth_and_sleep_consolidation",
                "GROWTH_EXACT_ZERO_DRIFT_AND_SLEEP_CONSOLIDATION_IMPROVED_SYNTHESIS_AND_NLL",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "zero_drift_24l_to_26l_sparse_expert",
                "zero_drift_growth",
                rel_path,
            ],
        );
        mech_class.insert(
            "zero_drift_24l_to_26l_sparse_expert".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "routed_sparse_expert_nullspace_lm_head",
                "nullspace_sleep_consolidation",
                rel_path,
            ],
        );
        mech_class.insert(
            "routed_sparse_expert_nullspace_lm_head".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "ungated_recurrent_state_prefix_retention_bleed",
                "retractable_state",
                rel_path,
            ],
        );
        caps.insert("cap:zero_drift_growth".to_string());
        caps.insert("cap:nullspace_sleep_consolidation".to_string());
        caps.insert("cap:sleep_consolidation".to_string());
    }

    // Vault Note 28 — Wave Z3 (compact BF16 CommBridge negative result -> frozen-backbone comms empirical law)
    if verdicts
        .iter()
        .any(|v| v == "LATENT_BRIDGE_NO_SIGNIFICANT_TRANSFER_OVER_SOLO_BRIDGE")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_z3_frozen_backbone_comms_law",
                "rsi-lab",
                "frozen_rwkv7_post_hoc_latent_bridge",
                "LATENT_BRIDGE_NO_SIGNIFICANT_TRANSFER_OVER_SOLO_BRIDGE",
                "negative",
                rel_path,
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "compact_discrete_program_or_text_comms",
                "discrete_swarm_comms",
                rel_path,
            ],
        );
        mech_class.insert(
            "compact_discrete_program_or_text_comms".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "post_hoc_bilinear_bridge_ood_entity_overfit",
                "state_exchange",
                rel_path,
            ],
        );
        db.insert_strs(
            "retracted",
            &["post_hoc_frozen_rwkv7_latent_bridge_beats_text"],
        );
        caps.insert("cap:discrete_swarm_comms".to_string());
    }

    // Vault Note 29 — Wave X3-f (symmetric Rust-DSL <-> Python-subset AST zero-check recall recovery)
    if lower.contains("wave x3-f") && lower.contains("32/32") {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_x3f_symmetric_rust_py_recall_recovery",
                "rsi-lab",
                "zero_check_symmetric_dual_dsl_recall",
                "SYMMETRIC_RUST_PY_32_OF_32_ZERO_FALSE_CONSENSUS",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "symmetric_rust_py_ast_zero_check",
                "zero_check_self_verify",
                rel_path,
            ],
        );
        mech_class.insert(
            "symmetric_rust_py_ast_zero_check".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        caps.insert("cap:zero_check_self_verify".to_string());
    }

    // Vault Note 30 — Wave Y6 (7.95x lm_head norm dominance & mid-sequence gate drift diagnostic)
    if lower.contains("wave y6") && lower.contains("7.95") {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_y6_norm_imbalance_and_gate_drift",
                "rsi-lab",
                "modular_expert_composition_stability",
                "MIXED_OR_NEUTRAL_RESULTS_RECORDED",
                "negative",
                rel_path,
            ],
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "specialist_lm_head_norm_imbalance_and_gate_drift",
                "prompt_locked_modular",
                rel_path,
            ],
        );
    }

    // Vault Note 31 — Wave Z4 (Layer-0 input-injected gradient-trained latent telepathy filler survival)
    if lower.contains("wave z4") && lower.contains("input-injected") {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_z4_input_injected_latent_telepathy",
                "rsi-lab",
                "trained_input_injected_latent_telepathy",
                "FILLER_SURVIVAL_VERIFIED_F128",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "layer0_input_injected_soft_thought_telepathy",
                "trained_latent_telepathy",
                rel_path,
            ],
        );
        mech_class.insert(
            "layer0_input_injected_soft_thought_telepathy".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        caps.insert("cap:trained_latent_telepathy".to_string());
    }

    // Vault Note 32 — Wave Z5 (compressed K=4 latent telepathy RSI program synthesis 0/36 -> 36/36)
    if lower.contains("wave z5") && lower.contains("36/36") {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_z5_compressed_k4_telepathy_rsi",
                "rsi-lab",
                "compressed_latent_telepathy_rsi_synthesis",
                "COMPRESSED_K4_TELEPATHY_36_OF_36_SYNTHESIS",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "compressed_k4_latent_telepathy_codec",
                "trained_latent_telepathy",
                rel_path,
            ],
        );
        mech_class.insert(
            "compressed_k4_latent_telepathy_codec".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        caps.insert("cap:trained_latent_telepathy".to_string());
    }

    // Vault Note 33 — Wave Y6-v2 (check-gated Pareto hybrid) & Wave X4 (Boolean DSL)
    if lower.contains("wave y6-v2") && lower.contains("pareto") {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_y6v2_check_gated_pareto_hybrid",
                "rsi-lab",
                "cross_family_check_gated_hybrid",
                "CHECK_GATED_PARETO_DOMINANCE_VERIFIED",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "public_check_gated_rwkv7_qwen3_hybrid",
                "super_pareto_hybrid",
                rel_path,
            ],
        );
        mech_class.insert(
            "public_check_gated_rwkv7_qwen3_hybrid".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        caps.insert("cap:super_pareto_hybrid".to_string());
    }

    // Vault Note 34 — Wave Z6 (Multi-hop zero-label latent supremacy over live English text)
    if !doc_id.starts_with("00-") && lower.contains("wave z6") && lower.contains("multi-hop") && !lower.contains("wave z7") {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_z6_multihop_zero_label_latent_supremacy",
                "rsi-lab",
                "multihop_zero_label_latent_supremacy",
                "MULTIHOP_ZERO_LABEL_LATENT_SUPREMACY_VERIFIED",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "depends_on",
            &[
                "rsi_wave_z6_multihop_zero_label_latent_supremacy",
                "wave_z6_zeroshot_text_accuracy_supremacy",
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "multihop_zero_label_latent_supremacy_relay",
                "trained_latent_telepathy",
                rel_path,
            ],
        );
        mech_class.insert(
            "multihop_zero_label_latent_supremacy_relay".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        caps.insert("cap:trained_latent_telepathy".to_string());
        caps.insert("cap:multihop_latent_supremacy".to_string());
    }

    // Vault Note 35 — Wave Y6-v3 (Prompt-Locked Modular E=2 Super-Pareto Hybrid) &
    //                 Wave X5 (Blind Single-Use Lockbox Falsification of Same-Model Consensus)
    if !doc_id.starts_with("00-")
        && verdicts
            .iter()
            .any(|v| v == "TRACK_A_PROMPT_LOCKED_ROUTED_HEAD_UNIFIED_WIN_AND_TRACK_B_ACCELERATED_PARETO")
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_y6v3_prompt_locked_super_pareto",
                "rsi-lab",
                "modular_expert_composition_stability",
                "TRACK_A_PROMPT_LOCKED_ROUTED_HEAD_UNIFIED_WIN_AND_TRACK_B_ACCELERATED_PARETO",
                "positive",
                rel_path,
            ],
        );
        db.insert_strs(
            "superseded_by",
            &[
                "rsi_wave_y6_norm_imbalance_and_gate_drift",
                "rsi_wave_y6v3_prompt_locked_super_pareto",
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "rsi-lab",
                "prompt_locked_modular_routed_head_rwkv7",
                "prompt_locked_modular",
                rel_path,
            ],
        );
        mech_class.insert(
            "prompt_locked_modular_routed_head_rwkv7".to_string(),
            EvidenceClass::VaultNote.as_str().to_string(),
        );
        caps.insert("cap:prompt_locked_modular".to_string());
        caps.insert("cap:super_pareto_hybrid".to_string());
    }
    if !doc_id.starts_with("00-") && lower.contains("wave x5") && lower.contains("no_advance") && !lower.contains("wave x7") {
        db.insert_strs(
            "claim",
            &[
                "rsi_wave_x5_same_model_consensus_falsification",
                "rsi-lab",
                "same_model_zero_check_false_consensus_independence",
                "NO_ADVANCE",
                "negative",
                rel_path,
            ],
        );
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "same_model_dual_dsl_correlated_false_consensus",
                "cross_model_zero_check",
                rel_path,
            ],
        );
        db.insert_strs(
            "retracted",
            &["same_model_dual_dsl_guarantees_zero_false_consensus"],
        );
        caps.insert("cap:cross_model_zero_check".to_string());
    }

    // === Sprint 3-5 Empirical Vault Notes 36..42 (Waves Z7/Z8/Z9, X6/X7, Y7/Y8, E1-E4) ===
    if !doc_id.starts_with("00-") {
        // Vault Note 36 — Wave Z7 (Retracts Z6 zero-shot text accuracy claim; falsifies FP16 Hop-2 ceiling)
        if lower.contains("wave z7")
            && (verdicts.iter().any(|v| v == "FEWSHOT_TEXT_HIGHER_ACCURACY")
                || lower.contains("fp16"))
            && !lower.contains("wave z8")
        {
            db.insert_strs("retracted", &["wave_z6_zeroshot_text_accuracy_supremacy"]);
            db.insert_strs("retracted", &["hop2_wire_quantization_is_latent_ceiling"]);
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_z7_blind_latent_ood_drop",
                    "rsi-lab",
                    "multihop_latent_ood_parity_generalization",
                    "OOD_PARITY_DROP_10_OF_32_AND_FP16_EQ_INT8",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_z7_fewshot_text_accuracy_retraction",
                    "rsi-lab",
                    "multihop_latent_vs_fewshot_text_pareto",
                    "FEWSHOT_TEXT_HIGHER_ACCURACY",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "latent_bridge_ood_parity_orthogonal_noise_leak",
                    "state_exchange",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "underprompted_zeroshot_text_baseline_artifact",
                    "evidence_ir",
                    rel_path,
                ],
            );
            caps.insert("cap:blind_lockbox".to_string());
        }

        // Vault Note 37 — Wave X6 (Cross-model lockbox v2 NO_ADVANCE) & Wave Y7 (E=3 modular Pareto 1.641x)
        if lower.contains("wave x6")
            && (lower.contains("no_advance") || lower.contains("cross-model"))
            && !lower.contains("wave x7")
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_x6_cross_model_lockbox_v2_no_advance",
                    "rsi-lab",
                    "zero_check_blind_lockbox_false_consensus",
                    "NO_ADVANCE",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "cross_model_nested_prose_false_consensus",
                    "formal_verification",
                    rel_path,
                ],
            );
            caps.insert("cap:cross_model_zero_check".to_string());
        }
        if lower.contains("wave y7") && (lower.contains("e = 3") || lower.contains("e=3")) {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_y7_e3_modular_pareto",
                    "rsi-lab",
                    "continual_e3_modular_pareto_hybrid",
                    "E3_MODULAR_CHECK_GATED_PARETO_1P641X",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "e3_tetrahedral_prompt_locked_routed_head",
                    "prompt_locked_modular",
                    rel_path,
                ],
            );
            mech_class.insert(
                "e3_tetrahedral_prompt_locked_routed_head".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:prompt_locked_modular".to_string());
            caps.insert("cap:super_pareto_hybrid".to_string());
        }

        // Vault Note 38 — Wave Z8 (Supersedes Z7 OOD drop 10/32 -> 29/32 & beats 16/32-tok 2-shot text acc + 14.7x compose speed)
        if lower.contains("wave z8")
            && (lower.contains("29/32") || lower.contains("alpha_res"))
            && !lower.contains("wave z9")
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_z8_noise_projected_ood_29_of_32",
                    "rsi-lab",
                    "multihop_latent_ood_parity_generalization",
                    "NOISE_PROJECTED_LATENT_OOD_29_OF_32_VERIFIED",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "superseded_by",
                &[
                    "rsi_wave_z7_blind_latent_ood_drop",
                    "rsi_wave_z8_noise_projected_ood_29_of_32",
                ],
            );
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_z8_latent_beats_fewshot_text_acc_and_14p7x_speed",
                    "rsi-lab",
                    "multihop_latent_vs_fewshot_text_pareto",
                    "LATENT_256B_BEATS_16_32TOK_2SHOT_TEXT_ACC_AND_14P7X_SPEED",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "superseded_by",
                &[
                    "rsi_wave_z7_fewshot_text_accuracy_retraction",
                    "rsi_wave_z8_latent_beats_fewshot_text_acc_and_14p7x_speed",
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "alpha_res_zero_u_slot_256b_latent_codec",
                    "noise_projected_latent_telepathy",
                    rel_path,
                ],
            );
            mech_class.insert(
                "alpha_res_zero_u_slot_256b_latent_codec".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:noise_projected_latent_telepathy".to_string());
            caps.insert("cap:trained_latent_telepathy".to_string());
            caps.insert("cap:multihop_latent_supremacy".to_string());
        }

        // Vault Note 39 — Wave X7 (Indent scope isolation 8/8 vs 2/8, retracts bespoke 220-tok SPEC_IR) & Wave Y8
        if lower.contains("wave x7")
            && (lower.contains("spec_ir") || lower.contains("indentation"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_x7_indent_scope_isolation_24_of_24",
                    "rsi-lab",
                    "zero_check_prose_indent_scope_isolation",
                    "INDENTED_SCOPE_24_OF_24_ZERO_FALSE_CONSENSUS",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_x7_spec_ir_falsification",
                    "rsi-lab",
                    "zero_check_spec_ir_viability",
                    "NO_ADVANCE",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "retracted",
                &["bespoke_220tok_spec_ir_for_small_frozen_models"],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "stripped_zero_indent_bullet_scope_ambiguity",
                    "formal_verification",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "bespoke_ood_spec_ir_syntax_collapse_121_of_128",
                    "typed_interchange",
                    rel_path,
                ],
            );
            caps.insert("cap:indent_preserved_specs".to_string());
        }
        if lower.contains("wave y8")
            && (verdicts
                .iter()
                .any(|v| v == "WAVE_Y8_MIXED_OR_NEGATIVE_RECORDED")
                || lower.contains("utility-guided")
                || lower.contains("track c"))
            && !lower.contains("wave z9")
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_y8_utility_topk_and_arch16_pilot",
                    "rsi-lab",
                    "arch16_quad_pillar_unification",
                    "WAVE_Y8_MIXED_OR_NEGATIVE_RECORDED",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "saturated_dev_utility_matrix_no_lofo_cv",
                    "split_quarantine",
                    rel_path,
                ],
            );
        }

        // Vault Note 40 — Wave E1 (FIRST blind zero-check ADVANCE_BLIND_LOCKBOX 24/24 Egglog formal proofs)
        //                 & Wave E2 (3 nested Gen-6 subroutines -47.3% bytecode, full-paren sleep mismatch)
        if lower.contains("wave e1")
            && lower.contains("egglog")
            && (verdicts.iter().any(|v| v == "ADVANCE_BLIND_LOCKBOX") || lower.contains("24/24"))
            && !lower.contains("wave e4")
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_e1_egglog_formal_blind_lockbox_v4",
                    "rsi-lab",
                    "zero_check_blind_lockbox_false_consensus",
                    "ADVANCE_BLIND_LOCKBOX",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "superseded_by",
                &[
                    "rsi_wave_x6_cross_model_lockbox_v2_no_advance",
                    "rsi_wave_e1_egglog_formal_blind_lockbox_v4",
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "live_egglog_formal_dual_ast_equiv_prover",
                    "egglog_formal_equiv",
                    rel_path,
                ],
            );
            mech_class.insert(
                "live_egglog_formal_dual_ast_equiv_prover".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:egglog_formal_equiv".to_string());
            caps.insert("cap:formal_verification".to_string());
            caps.insert("cap:blind_lockbox".to_string());
        }
        if lower.contains("wave e2")
            && (lower.contains("gen-6") || lower.contains("47.27") || lower.contains("47.3"))
            && !lower.contains("wave e3")
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_e2_gen6_egglog_bytecode_compression",
                    "rsi-lab",
                    "gen6_egglog_bytecode_skill_compression",
                    "GEN6_SUBROUTINES_MINUS_47P3PCT_BYTECODE_100PCT_PRESERVED",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_e2_full_paren_sleep_mismatch",
                    "rsi-lab",
                    "egglog_multiform_sleep_consolidation",
                    "FULL_PAREN_PRINTER_NLL_MISMATCH_11_OF_36_VS_20_OF_36_BASE",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "egglog_anti_unification_gen6_bytecode_compressor",
                    "egglog_skill_compression",
                    rel_path,
                ],
            );
            mech_class.insert(
                "egglog_anti_unification_gen6_bytecode_compressor".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "fully_parenthesized_sleep_printer_nll_mismatch",
                    "structural_refactoring",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "unverified_rewrite_silent_semantic_corruption",
                    "formal_verification",
                    rel_path,
                ],
            );
            caps.insert("cap:egglog_skill_compression".to_string());
        }

        // Vault Note 41 — Wave E3 (Precedence-aware M=3 Egglog sleep +38.9 pp 34/36, supersedes E2 mismatch)
        //                 & Wave E4 (27/32 Egglog formal replication catching 2 silent Qwen3-8B bugs; 62/64 thinking truncation)
        if lower.contains("wave e3") && (lower.contains("34/36") || lower.contains("precedence")) {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_e3_precedence_egglog_sleep_34_of_36",
                    "rsi-lab",
                    "egglog_multiform_sleep_consolidation",
                    "PRECEDENCE_EGGLOG_M3_SLEEP_PLUS_38P9PP_34_OF_36_VERIFIED",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "superseded_by",
                &[
                    "rsi_wave_e2_full_paren_sleep_mismatch",
                    "rsi_wave_e3_precedence_egglog_sleep_34_of_36",
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "precedence_aware_egglog_m3_sleep_consolidation",
                    "egglog_precedence_sleep",
                    rel_path,
                ],
            );
            mech_class.insert(
                "precedence_aware_egglog_m3_sleep_consolidation".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:egglog_precedence_sleep".to_string());
            caps.insert("cap:sleep_consolidation".to_string());
            caps.insert("cap:egglog_skill_compression".to_string());
        }
        if lower.contains("wave e4") && (lower.contains("27/32") || lower.contains("lockbox v5")) {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_e4_egglog_v5_replication_27_of_32",
                    "rsi-lab",
                    "egglog_formal_cross_model_replication_v5",
                    "EGGLOG_FORMAL_27_OF_32_CAUGHT_2_SILENT_QWEN3_BUGS",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_e4_unconstrained_thinking_no_advance",
                    "rsi-lab",
                    "unconstrained_thinking_token_budget_safety",
                    "NO_ADVANCE",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "retracted",
                &["unconstrained_896tok_thinking_mode_without_hard_cap"],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "unconstrained_thinking_truncation_62_of_64",
                    "bounded_frontier",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "qwen3_silent_wrong_accept_without_egglog_cross_check",
                    "formal_verification",
                    rel_path,
                ],
            );
            caps.insert("cap:egglog_formal_equiv".to_string());
        }

        // Vault Note 42 — Wave Z9 (Full arch-16 Quad-Pillar Unification: ADVANCE_ARCH16_QUAD_PILLAR_VERIFIED)
        if verdicts
            .iter()
            .any(|v| v == "ADVANCE_ARCH16_QUAD_PILLAR_VERIFIED")
            || (lower.contains("wave z9") && lower.contains("quad-pillar"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_z9_arch16_quad_pillar_verified",
                    "rsi-lab",
                    "arch16_quad_pillar_unification",
                    "ADVANCE_ARCH16_QUAD_PILLAR_VERIFIED",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "superseded_by",
                &[
                    "rsi_wave_y8_utility_topk_and_arch16_pilot",
                    "rsi_wave_z9_arch16_quad_pillar_verified",
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "arch16_quad_pillar_unified_rsi_stack",
                    "quad_pillar_unification",
                    rel_path,
                ],
            );
            mech_class.insert(
                "arch16_quad_pillar_unified_rsi_stack".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:quad_pillar_unification".to_string());
            caps.insert("cap:noise_projected_latent_telepathy".to_string());
            caps.insert("cap:egglog_formal_equiv".to_string());
            caps.insert("cap:egglog_skill_compression".to_string());
            caps.insert("cap:prompt_locked_modular".to_string());
            caps.insert("cap:super_pareto_hybrid".to_string());
        }

        // === Sprint 6 Empirical Vault Notes 43..44 (Waves E4b, R1, Z10) ===

        // Vault Note 43 — Wave E4b (2-Stage Hard-Capped Thinking 31/32, 0/40 truncations,
        //                 5 live syntactic-diff Egglog rewrite proofs, 7/8 E-class repairs;
        //                 supersedes Wave E4 unconstrained thinking truncation!)
        if lower.contains("wave e4b")
            && (lower.contains("31/32")
                || lower.contains("capped-thinking")
                || lower.contains("hard-capped thinking"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_e4b_capped_think_syntactic_egglog_31_of_32",
                    "rsi-lab",
                    "unconstrained_thinking_token_budget_safety",
                    "ADVANCE_BLIND_LOCKBOX",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "superseded_by",
                &[
                    "rsi_wave_e4_unconstrained_thinking_no_advance",
                    "rsi_wave_e4b_capped_think_syntactic_egglog_31_of_32",
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "two_stage_capped_think_syntactic_egglog_prover",
                    "capped_think_egglog_syntactic_proofs",
                    rel_path,
                ],
            );
            mech_class.insert(
                "two_stage_capped_think_syntactic_egglog_prover".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:capped_think_egglog_syntactic_proofs".to_string());
            caps.insert("cap:egglog_formal_equiv".to_string());
            caps.insert("cap:formal_verification".to_string());
            caps.insert("cap:blind_lockbox".to_string());
        }

        // Vault Note 44 — Wave R1 (Stacked M=3 +25 pp overfitting immunity, honest Gen-0 ceiling)
        //                 & Wave Z10 (18/32 sleep+latent ADVANCE_BLIND_LOCKBOX & alpha_res=0.0 hard-pin)
        if lower.contains("wave r1")
            && (lower.contains("stacked") || lower.contains("overfitting"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_r1_stacked_egglog_m3_overfitting_immunity",
                    "rsi-lab",
                    "stacked_multigen_egglog_m3_sleep_overfitting_immunity",
                    "STACKED_EGGLOG_M3_PLUS_25PP_OVERFITTING_IMMUNITY_VERIFIED",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_r1_inline_formula_gen0_ceiling_no_advance",
                    "rsi-lab",
                    "stacked_rsi_lockbox_v1_gen0_headroom",
                    "NO_ADVANCE",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "retracted",
                &["inline_formula_prompts_provide_stacked_gen0_headroom"],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "stacked_gen2_1form_catastrophic_forgetting_minus_25pp",
                    "egglog_precedence_sleep",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "inline_formula_prompt_gen0_ceiling_saturation",
                    "blind_lockbox",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "stacked_gen2_egglog_m3_overfitting_shield",
                    "stacked_egglog_m3_immunity",
                    rel_path,
                ],
            );
            mech_class.insert(
                "stacked_gen2_egglog_m3_overfitting_shield".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:stacked_egglog_m3_immunity".to_string());
            caps.insert("cap:egglog_precedence_sleep".to_string());
        }
        if lower.contains("wave z10")
            && (lower.contains("18/32") || lower.contains("alpha_res"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_z10_sleep_latent_compounding_v2_advance",
                    "rsi-lab",
                    "compounding_latent_telepathy_and_egglog_sleep",
                    "ADVANCE_BLIND_LOCKBOX",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "retracted",
                &["dev_val_selection_of_alpha_res_generalizes_to_ood_parity"],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "in_dist_dev_val_alpha_res_leak_to_ood_parity",
                    "noise_projected_latent_telepathy",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "hard_pinned_alpha_res_zero_sleep_latent_26l",
                    "sleep_latent_compounding",
                    rel_path,
                ],
            );
            mech_class.insert(
                "hard_pinned_alpha_res_zero_sleep_latent_26l".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:sleep_latent_compounding".to_string());
            caps.insert("cap:alpha_res_zero_hard_pin".to_string());
            caps.insert("cap:noise_projected_latent_telepathy".to_string());
            caps.insert("cap:blind_lockbox".to_string());
        }

        // === Sprint 7-9 Empirical Vault Notes 45..50 (Waves Z11, R2, E5, S2, N1, H1, S3, N2, H2) ===

        // Vault Note 45 — Wave Z11 (Hard-pinned alpha_res=0.0 27/32 ADVANCE_BLIND_LOCKBOX,
        //                 +6/-0 VM sleep compounding p=0.0156) & Wave R2 (Pure-prose monotone
        //                 0 -> 8 -> 15/48 & 48/48 Quad-Hybrid; supersedes R1 Gen-0 ceiling)
        if lower.contains("wave z11")
            && (lower.contains("27/32") || lower.contains("hard-pinned") || lower.contains("hardpin"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_z11_hardpin_latent_sleep_27_of_32",
                    "rsi-lab",
                    "hard_pinned_sleep_latent_compounding_v3",
                    "ADVANCE_BLIND_LOCKBOX",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "hard_pinned_z11_256b_latent_sleep_26l",
                    "hard_pinned_z11_sleep_latent",
                    rel_path,
                ],
            );
            mech_class.insert(
                "hard_pinned_z11_256b_latent_sleep_26l".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:hard_pinned_z11_sleep_latent".to_string());
            caps.insert("cap:sleep_latent_compounding".to_string());
            caps.insert("cap:alpha_res_zero_hard_pin".to_string());
            caps.insert("cap:blind_lockbox".to_string());
        }
        if lower.contains("wave r2")
            && (lower.contains("15/48") || lower.contains("pure-prose") || lower.contains("monotone"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_r2_pure_prose_monotone_stacked_15_of_48",
                    "rsi-lab",
                    "stacked_rsi_lockbox_v1_gen0_headroom",
                    "PURE_PROSE_MONOTONE_0_8_15_OF_48_QUAD_HYBRID_48_OF_48",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "superseded_by",
                &[
                    "rsi_wave_r1_inline_formula_gen0_ceiling_no_advance",
                    "rsi_wave_r2_pure_prose_monotone_stacked_15_of_48",
                ],
            );
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_r2_forged_claim_gen1_formal_no_advance",
                    "rsi-lab",
                    "stacked_multigen_zero_forged_claim_gate",
                    "NO_ADVANCE",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "gen1_sparse_public_check_forged_claims_2_of_48",
                    "blind_lockbox",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "pure_prose_monotone_stacked_egglog_sleep",
                    "monotone_stacked_rsi",
                    rel_path,
                ],
            );
            mech_class.insert(
                "pure_prose_monotone_stacked_egglog_sleep".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:monotone_stacked_rsi".to_string());
            caps.insert("cap:stacked_egglog_m3_immunity".to_string());
        }

        // Vault Note 46 — Wave E5 (4-Register Adversarial Lockbox v7 honest NO_ADVANCE,
        //                 448-token code-length cliff isolated, 0 false consensus)
        if lower.contains("wave e5")
            && (lower.contains("448") || lower.contains("lockbox v7") || lower.contains("4-register"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_e5_adv_4reg_truncation_cliff_no_advance",
                    "rsi-lab",
                    "four_register_448tok_code_length_cliff",
                    "NO_ADVANCE",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "retracted",
                &["fixed_448tok_code_cap_suffices_for_4reg_coupled_specs"],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "four_register_448tok_code_cap_truncation_64_of_64",
                    "bounded_frontier",
                    rel_path,
                ],
            );
            caps.insert("cap:fail_closed_zero_false_consensus".to_string());
        }

        // Vault Note 47 — Wave S2 (2,048 simultaneous live RWKV7-G1j-1.5B agents on 1 GB10,
        //                 2,398 tok/s, exact O(1) context invariance vs Qwen3-8B KV-cache wall)
        if lower.contains("wave s2")
            && (lower.contains("2,048") || lower.contains("mega-swarm") || lower.contains("2398") || lower.contains("2,398"))
            && !lower.contains("wave s3")
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_s2_rwkv7_2048_agent_o1_mega_swarm",
                    "rsi-lab",
                    "rwkv7_o1_state_mega_concurrency",
                    "RWKV7_2048_AGENTS_2398_TOKS_O1_CONTEXT_INVARIANT",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "qwen3_kv_cache_linear_context_wall_613mb_per_agent",
                    "o1_mega_swarm",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "rwkv7_o1_state_2048_agent_cuda_swarm",
                    "o1_mega_swarm",
                    rel_path,
                ],
            );
            mech_class.insert(
                "rwkv7_o1_state_2048_agent_cuda_swarm".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:o1_mega_swarm".to_string());
        }

        // Vault Note 48 — Wave N1 (noble-lang vs Rust-DSL vs Steel: 0/60 zero-prior Noble,
        //                 Steel==Rust 92.9% consensus) & Wave H1 (N=88 Hard Frontier established)
        if lower.contains("wave n1")
            && (lower.contains("noble") || lower.contains("steel"))
            && !lower.contains("wave n2")
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_n1_noble_zero_prior_direct_synth_0_of_60",
                    "rsi-lab",
                    "direct_zero_prior_noble_synthesis",
                    "ZERO_PRIOR_NOBLE_0_OF_60_STATIC_SHIELD_91_100PCT",
                    "negative",
                    rel_path,
                ],
            );
            db.insert_strs(
                "retracted",
                &["zero_shot_direct_noble_synthesis_on_untrained_llms"],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "zero_prior_concatenative_noble_stack_rejections_59_of_60",
                    "noble_certified_lowering",
                    rel_path,
                ],
            );
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_n1_steel_rust_consensus_92p9pct",
                    "rsi-lab",
                    "cross_paradigm_steel_rust_consensus",
                    "STEEL_RUST_CONSENSUS_13_OF_14_92P9PCT_8_EGGLOG_PROOFS",
                    "positive",
                    rel_path,
                ],
            );
            caps.insert("cap:formal_verification".to_string());
        }
        if lower.contains("wave h1")
            && (lower.contains("humaneval+") || lower.contains("compiler-lab") || lower.contains("n = 88"))
            && !lower.contains("wave h2")
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_h1_hard_frontier_88_benchmark_established",
                    "rsi-lab",
                    "hard_frontier_coding_rsi_n88",
                    "H1_N88_FRONTIER_ESTABLISHED_INKLING_64_DIFF_57_QWEN3_50",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "failure_mode",
                &[
                    "rsi-lab",
                    "qwen3_priority_tiebreak_suboptimal_vs_inkling_57_vs_64",
                    "hard_frontier_cross_model_repair",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "hard_frontier_n88_humaneval_compiler_swe_suite",
                    "hard_frontier_bench",
                    rel_path,
                ],
            );
            mech_class.insert(
                "hard_frontier_n88_humaneval_compiler_swe_suite".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:hard_frontier_bench".to_string());
        }

        // Vault Note 49 — Wave S3 (6,144 simultaneous live RWKV7-G1j-1.5B agents across 3 Sparks,
        //                 7,360 tok/s, 99.03% 3-way overlap, 3,072 tasks & 1,536-pair 256 B telepathy)
        if lower.contains("wave s3")
            && (lower.contains("6,144") || lower.contains("6144") || lower.contains("3-spark"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_s3_cluster_6144_agents_3spark_7360_toks",
                    "rsi-lab",
                    "multi_spark_rwkv7_cluster_scaling",
                    "CLUSTER_6144_AGENTS_7360_TOKS_99PCT_OVERLAP_VERIFIED",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "three_spark_6144_agent_rwkv7_cluster",
                    "cluster_6144_swarm",
                    rel_path,
                ],
            );
            mech_class.insert(
                "three_spark_6144_agent_rwkv7_cluster".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:cluster_6144_swarm".to_string());
            caps.insert("cap:o1_mega_swarm".to_string());
        }

        // Vault Note 50 — Wave N2 (Certified Rust->Noble lowering 33/36 = 91.7%, supersedes N1
        //                 zero-prior Noble 0/60; Egglog M=3 Noble sleep -0.473 nats) & Wave H2
        //                 (Hard Frontier RSI record 70/88 = 79.55%, +5/-0 vs Inkling, 9/16 SWE)
        if lower.contains("wave n2")
            && (lower.contains("33/36") || lower.contains("lowering") || lower.contains("0.473"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_n2_certified_rust_to_noble_lowering_91p7pct",
                    "rsi-lab",
                    "direct_zero_prior_noble_synthesis",
                    "RUST_TO_NOBLE_LOWERING_33_OF_36_91P7PCT_100PCT_CERTIFIED",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "superseded_by",
                &[
                    "rsi_wave_n1_noble_zero_prior_direct_synth_0_of_60",
                    "rsi_wave_n2_certified_rust_to_noble_lowering_91p7pct",
                ],
            );
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_n2_egglog_m3_noble_sleep_nll_drop",
                    "rsi-lab",
                    "egglog_m3_noble_sleep_acquisition",
                    "EGGLOG_M3_NOBLE_SLEEP_MINUS_0P473_NATS_BEATS_1FORM_P5E4",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "certified_rust_to_noble_lowering_and_egglog_sleep",
                    "noble_certified_lowering",
                    rel_path,
                ],
            );
            mech_class.insert(
                "certified_rust_to_noble_lowering_and_egglog_sleep".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:noble_certified_lowering".to_string());
            caps.insert("cap:formal_verification".to_string());
        }
        if lower.contains("wave h2")
            && (lower.contains("70/88") || lower.contains("79.55") || lower.contains("9/16"))
        {
            db.insert_strs(
                "claim",
                &[
                    "rsi_wave_h2_hard_frontier_record_70_of_88_rust_swe_9_of_16",
                    "rsi-lab",
                    "hard_frontier_coding_rsi_n88",
                    "HARD_FRONTIER_RECORD_70_OF_88_PLUS_5_VS_INKLING_9_OF_16_SWE",
                    "positive",
                    rel_path,
                ],
            );
            db.insert_strs(
                "mechanism",
                &[
                    "rsi-lab",
                    "inkling_priority_counterexample_diff_repair_n88",
                    "hard_frontier_cross_model_repair",
                    rel_path,
                ],
            );
            mech_class.insert(
                "inkling_priority_counterexample_diff_repair_n88".to_string(),
                EvidenceClass::VaultNote.as_str().to_string(),
            );
            caps.insert("cap:hard_frontier_cross_model_repair".to_string());
            caps.insert("cap:hard_frontier_bench".to_string());
        }
    }
}

fn ingest_mneme_bridge(cfg: &IngestConfig, db: &mut Database) -> MnemeBridgeReport {
    // Explicit hermetic `--offline` mode skips all external `mneme` subprocess invocations.
    if cfg.offline {
        let report = MnemeBridgeReport::offline("offline_committed_vault", 0);
        ingest_bridge_into_datalog(&report, db);
        return report;
    }

    // Path 1: Pre-captured snapshot JSON file (works offline on any host).
    if let Some(snap_path) = cfg.mneme_snapshot_file.as_deref() {
        if let Some(report) = MnemeCliBridge::parse_precaptured_snapshot(snap_path) {
            ingest_bridge_into_datalog(&report, db);
            return report;
        }
    }

    // Path 2: Live read-only `MnemeCliBridge` against `--mneme-vault <DIR>`.
    if let Some(vault_dir) = cfg.mneme_workspace_dir.as_deref() {
        let bridge = match &cfg.mneme_bin {
            Some(bin) => MnemeCliBridge::with_binary(bin),
            None => MnemeCliBridge::new(),
        };
        let report = bridge.query_vault(
            vault_dir,
            cfg.mneme_scope.as_deref(),
            cfg.mneme_at.as_deref(),
        );
        ingest_bridge_into_datalog(&report, db);
        return report;
    }

    let report = MnemeBridgeReport::offline("offline_committed_vault", 0);
    ingest_bridge_into_datalog(&report, db);
    report
}

fn ingest_environment_lab(
    onix_root: &Path,
    out: &mut Vec<SiblingEvidenceSummary>,
    db: &mut Database,
    caps: &mut BTreeSet<String>,
    mech_class: &mut BTreeMap<String, String>,
    counts: &mut BTreeMap<String, usize>,
) {
    let ev_root = onix_root.join("environment-lab").join("evidence");
    if !ev_root.is_dir() {
        return;
    }
    let mut dirs = sorted_subdirs(&ev_root);
    let mut ingested = 0usize;
    for dir in dirs.drain(..) {
        let suite = dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");
        for fname in [
            "aggregate_verdict.json",
            "qualification.json",
            "manifest.json",
        ] {
            let fpath = dir.join(fname);
            if !fpath.is_file() {
                continue;
            }
            if let Ok(bytes) = fs::read(&fpath) {
                let rel_path = format!("environment-lab/evidence/{suite}/{fname}");
                let digest = sha256_hex(&bytes);
                let text = String::from_utf8_lossy(&bytes);
                let summary = if let Ok(v) = parse_json(&text) {
                    summarize_env_json(suite, &v)
                } else {
                    format!("environment-lab suite `{suite}` ({fname})")
                };
                out.push(SiblingEvidenceSummary {
                    lab: "environment-lab".to_string(),
                    rel_path: rel_path.clone(),
                    sha256: digest,
                    evidence_class: EvidenceClass::MeasuredEvidence,
                    kind: fname.to_string(),
                    summary,
                });
                ingested += 1;

                if suite.contains("lockbox") && fname == "aggregate_verdict.json" {
                    let cid = format!("envlab_{suite}");
                    db.insert_strs(
                        "claim",
                        &[
                            &cid,
                            "environment-lab",
                            suite,
                            "SEALED_LOCKBOX_CONSUMED",
                            "positive",
                            &rel_path,
                        ],
                    );
                    db.insert_strs(
                        "mechanism",
                        &[
                            "environment-lab",
                            "single_use_blind_lockbox_grader",
                            "blind_lockbox",
                            &rel_path,
                        ],
                    );
                    mech_class.insert(
                        "single_use_blind_lockbox_grader".to_string(),
                        EvidenceClass::MeasuredEvidence.as_str().to_string(),
                    );
                    caps.insert("cap:blind_lockbox".to_string());
                }
                break; // One primary summary file per evidence subdir to keep facts concise
            }
        }
    }
    counts.insert("environment-lab".to_string(), ingested);
}

fn summarize_env_json(suite: &str, v: &JsonValue) -> String {
    if let Some(arms) = v.get("arms").and_then(JsonValue::as_array) {
        return format!("lockbox suite `{suite}` with {} graded arms", arms.len());
    }
    if let Some(attempt) = v.get("attempt_id").and_then(JsonValue::as_str) {
        return format!("lockbox attempt `{attempt}`");
    }
    if let Some(schema) = v.get("schema").and_then(JsonValue::as_str) {
        return format!("suite `{suite}` ({schema})");
    }
    format!("environment-lab evidence `{suite}`")
}

fn ingest_memory_lab(
    onix_root: &Path,
    out: &mut Vec<SiblingEvidenceSummary>,
    db: &mut Database,
    caps: &mut BTreeSet<String>,
    mech_class: &mut BTreeMap<String, String>,
    counts: &mut BTreeMap<String, usize>,
) {
    let ev_root = onix_root.join("memory-lab").join("evidence");
    if !ev_root.is_dir() {
        return;
    }
    let mut ingested = 0usize;
    for dir in sorted_subdirs(&ev_root) {
        let suite = dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");
        let manifest = dir.join("manifest.json");
        if !manifest.is_file() {
            continue;
        }
        if let Ok(bytes) = fs::read(&manifest) {
            let rel_path = format!("memory-lab/evidence/{suite}/manifest.json");
            let digest = sha256_hex(&bytes);
            let text = String::from_utf8_lossy(&bytes);
            let scope_str = parse_json(&text)
                .ok()
                .and_then(|v| {
                    v.get("scope")
                        .and_then(JsonValue::as_str)
                        .map(ToString::to_string)
                })
                .unwrap_or_else(|| format!("memory-lab suite `{suite}`"));
            let short_summary: String = scope_str.chars().take(160).collect();

            out.push(SiblingEvidenceSummary {
                lab: "memory-lab".to_string(),
                rel_path: rel_path.clone(),
                sha256: digest,
                evidence_class: EvidenceClass::MeasuredEvidence,
                kind: "manifest.json".to_string(),
                summary: short_summary,
            });
            ingested += 1;

            if suite == "fast-weight-vs-retractable" {
                db.insert_strs(
                    "claim",
                    &[
                        "memlab_fast_weight_retraction_collateral",
                        "memory-lab",
                        "fast_weight_in_place_retraction_safety",
                        "IN_PLACE_FAST_WEIGHT_RETRACTION_COLLATERAL_DAMAGE",
                        "negative",
                        &rel_path,
                    ],
                );
                db.insert_strs(
                    "mechanism",
                    &[
                        "memory-lab",
                        "cls_hybrid_retractable_memory",
                        "retractable_state",
                        &rel_path,
                    ],
                );
                mech_class.insert(
                    "cls_hybrid_retractable_memory".to_string(),
                    EvidenceClass::MeasuredEvidence.as_str().to_string(),
                );
                caps.insert("cap:retractable_state".to_string());
            } else if suite == "memt-latent-state-comparison" {
                db.insert_strs(
                    "mechanism",
                    &[
                        "memory-lab",
                        "snapshot_rollback_lineage_retraction",
                        "retractable_state",
                        &rel_path,
                    ],
                );
                mech_class.insert(
                    "snapshot_rollback_lineage_retraction".to_string(),
                    EvidenceClass::MeasuredEvidence.as_str().to_string(),
                );
                caps.insert("cap:retractable_state".to_string());
            } else if suite == "neurowl-bfo-abduction-comparison" {
                db.insert_strs(
                    "mechanism",
                    &[
                        "memory-lab",
                        "bfo_snap_span_non_gating_abduction",
                        "retractable_state",
                        &rel_path,
                    ],
                );
                mech_class.insert(
                    "bfo_snap_span_non_gating_abduction".to_string(),
                    EvidenceClass::MeasuredEvidence.as_str().to_string(),
                );
            } else if suite == "bitemporal-valid-time-revision" {
                db.insert_strs(
                    "mechanism",
                    &[
                        "memory-lab",
                        "bitemporal_valid_time_supersession",
                        "retractable_state",
                        &rel_path,
                    ],
                );
                mech_class.insert(
                    "bitemporal_valid_time_supersession".to_string(),
                    EvidenceClass::MeasuredEvidence.as_str().to_string(),
                );
            }
        }
    }
    counts.insert("memory-lab".to_string(), ingested);
}

fn ingest_data_lab(
    onix_root: &Path,
    out: &mut Vec<SiblingEvidenceSummary>,
    db: &mut Database,
    caps: &mut BTreeSet<String>,
    mech_class: &mut BTreeMap<String, String>,
    counts: &mut BTreeMap<String, usize>,
) {
    let mut ingested = 0usize;
    let ev_root = onix_root.join("data-lab").join("evidence");
    if ev_root.is_dir() {
        for dir in sorted_subdirs(&ev_root) {
            let suite = dir
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown");
            let manifest = dir.join("manifest.json");
            if !manifest.is_file() {
                continue;
            }
            if let Ok(bytes) = fs::read(&manifest) {
                let rel_path = format!("data-lab/evidence/{suite}/manifest.json");
                let digest = sha256_hex(&bytes);
                let text = String::from_utf8_lossy(&bytes);
                let summary = parse_json(&text)
                    .ok()
                    .and_then(|v| {
                        v.get("scope")
                            .or_else(|| v.get("schema"))
                            .and_then(JsonValue::as_str)
                            .map(|s| s.chars().take(160).collect())
                    })
                    .unwrap_or_else(|| format!("data-lab suite `{suite}`"));
                out.push(SiblingEvidenceSummary {
                    lab: "data-lab".to_string(),
                    rel_path: rel_path.clone(),
                    sha256: digest,
                    evidence_class: EvidenceClass::MeasuredEvidence,
                    kind: "manifest.json".to_string(),
                    summary,
                });
                ingested += 1;

                if suite == "rsi-split-quarantine-and-target-cohorts" {
                    db.insert_strs(
                        "mechanism",
                        &[
                            "data-lab",
                            "transitive_split_quarantine_audit",
                            "split_quarantine",
                            &rel_path,
                        ],
                    );
                    mech_class.insert(
                        "transitive_split_quarantine_audit".to_string(),
                        EvidenceClass::MeasuredEvidence.as_str().to_string(),
                    );
                    caps.insert("cap:split_quarantine".to_string());
                } else if suite == "ontoaxiom-cohort-and-functorial-migration" {
                    db.insert_strs(
                        "mechanism",
                        &[
                            "data-lab",
                            "functorial_schema_migration_cohorts",
                            "structural_refactoring",
                            &rel_path,
                        ],
                    );
                    mech_class.insert(
                        "functorial_schema_migration_cohorts".to_string(),
                        EvidenceClass::MeasuredEvidence.as_str().to_string(),
                    );
                }
            }
        }
    }

    // Inspect Cairn change proposals in data-lab (e.g., cryptographic split rehash blocker!)
    let cairn_changes = onix_root.join("data-lab").join(".cairn").join("changes");
    if cairn_changes.is_dir() {
        for dir in sorted_subdirs(&cairn_changes) {
            let cname = dir
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown");
            let prop = dir.join("proposal.md");
            if !prop.is_file() {
                continue;
            }
            if let Ok(bytes) = fs::read(&prop) {
                let rel_path = format!("data-lab/.cairn/changes/{cname}/proposal.md");
                let digest = sha256_hex(&bytes);
                let text = String::from_utf8_lossy(&bytes);
                let lower = text.to_lowercase();
                out.push(SiblingEvidenceSummary {
                    lab: "data-lab".to_string(),
                    rel_path: rel_path.clone(),
                    sha256: digest,
                    evidence_class: EvidenceClass::LocalRepoInspection,
                    kind: "cairn-proposal".to_string(),
                    summary: format!("data-lab Cairn change `{cname}`"),
                });
                ingested += 1;

                if lower.contains("non-cryptographic") && lower.contains("blocker") {
                    db.insert_strs(
                        "claim",
                        &[
                            "datalab_split_audit_non_crypto_blocker",
                            "data-lab",
                            "beyond_rules_r1_split_hygiene",
                            "OPEN_NO_GO_BLOCKER_NON_CRYPTO_SPLIT_AUDIT",
                            "negative",
                            &rel_path,
                        ],
                    );
                    db.insert_strs(
                        "failure_mode",
                        &[
                            "data-lab",
                            "non_cryptographic_manifest_split_audit",
                            "evidence_ir",
                            &rel_path,
                        ],
                    );
                    db.insert_strs(
                        "mechanism",
                        &[
                            "data-lab",
                            "verified_raw_payload_sha256_split_rehash",
                            "split_quarantine",
                            &rel_path,
                        ],
                    );
                    mech_class.insert(
                        "verified_raw_payload_sha256_split_rehash".to_string(),
                        EvidenceClass::LocalRepoInspection.as_str().to_string(),
                    );
                    caps.insert("cap:split_quarantine".to_string());
                }
            }
        }
    }

    counts.insert("data-lab".to_string(), ingested);
}

fn ingest_inference_lab(
    onix_root: &Path,
    out: &mut Vec<SiblingEvidenceSummary>,
    db: &mut Database,
    _caps: &mut BTreeSet<String>,
    mech_class: &mut BTreeMap<String, String>,
    counts: &mut BTreeMap<String, usize>,
) {
    let ev_root = onix_root.join("inference-lab").join("evidence");
    if !ev_root.is_dir() {
        return;
    }
    let mut ingested = 0usize;
    for dir in sorted_subdirs(&ev_root) {
        let batch = dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");
        // Check batch-level inputs.json or nested issue results
        let batch_inputs = dir.join("inputs.json");
        if batch_inputs.is_file() {
            if let Ok(bytes) = fs::read(&batch_inputs) {
                let rel_path = format!("inference-lab/evidence/{batch}/inputs.json");
                let digest = sha256_hex(&bytes);
                let text = String::from_utf8_lossy(&bytes);
                let summary = parse_json(&text)
                    .ok()
                    .and_then(|v| {
                        let suites = v
                            .get("suites")
                            .and_then(JsonValue::as_array)
                            .map_or(0, |a| a.len());
                        v.get("schema")
                            .and_then(JsonValue::as_str)
                            .map(|s| format!("{s} ({suites} suites)"))
                    })
                    .unwrap_or_else(|| format!("inference-lab `{batch}`"));
                out.push(SiblingEvidenceSummary {
                    lab: "inference-lab".to_string(),
                    rel_path: rel_path.clone(),
                    sha256: digest,
                    evidence_class: EvidenceClass::MeasuredEvidence,
                    kind: "inputs.json".to_string(),
                    summary,
                });
                ingested += 1;
                if batch == "batch9" {
                    db.insert_strs(
                        "mechanism",
                        &[
                            "inference-lab",
                            "bounded_sparse_quant_sys1_contract",
                            "loop_horizon",
                            &rel_path,
                        ],
                    );
                    mech_class.insert(
                        "bounded_sparse_quant_sys1_contract".to_string(),
                        EvidenceClass::MeasuredEvidence.as_str().to_string(),
                    );
                }
            }
        } else {
            // Count sub-issue suites inside batch1..batch6
            let subdirs = sorted_subdirs(&dir);
            if !subdirs.is_empty() {
                if let Some(first) = subdirs.first() {
                    let res = first.join("results.json");
                    if let Ok(bytes) = fs::read(&res) {
                        let sub_name = first
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("suite");
                        let rel_path =
                            format!("inference-lab/evidence/{batch}/{sub_name}/results.json");
                        out.push(SiblingEvidenceSummary {
                            lab: "inference-lab".to_string(),
                            rel_path,
                            sha256: sha256_hex(&bytes),
                            evidence_class: EvidenceClass::MeasuredEvidence,
                            kind: "batch-sample".to_string(),
                            summary: format!(
                                "inference-lab `{batch}` ({} issue suites)",
                                subdirs.len()
                            ),
                        });
                        ingested += 1;
                    }
                }
            }
        }
    }
    counts.insert("inference-lab".to_string(), ingested);
}

fn ingest_systems_lab(
    onix_root: &Path,
    out: &mut Vec<SiblingEvidenceSummary>,
    db: &mut Database,
    caps: &mut BTreeSet<String>,
    mech_class: &mut BTreeMap<String, String>,
    counts: &mut BTreeMap<String, usize>,
) {
    let ev_root = onix_root.join("systems-lab").join("evidence");
    if !ev_root.is_dir() {
        return;
    }
    let mut ingested = 0usize;
    for dir in sorted_subdirs(&ev_root) {
        let batch = dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");
        let manifest = dir.join("manifest.json");
        if !manifest.is_file() {
            continue;
        }
        if let Ok(bytes) = fs::read(&manifest) {
            let rel_path = format!("systems-lab/evidence/{batch}/manifest.json");
            let digest = sha256_hex(&bytes);
            let text = String::from_utf8_lossy(&bytes);
            let lower = text.to_lowercase();
            let artifact_count = parse_json(&text)
                .ok()
                .and_then(|v| {
                    v.get("artifact_sha256")
                        .and_then(JsonValue::as_object)
                        .map(BTreeMap::len)
                })
                .unwrap_or(0);
            out.push(SiblingEvidenceSummary {
                lab: "systems-lab".to_string(),
                rel_path: rel_path.clone(),
                sha256: digest,
                evidence_class: EvidenceClass::MeasuredEvidence,
                kind: "manifest.json".to_string(),
                summary: format!("systems-lab `{batch}` ({artifact_count} hashed artifacts)"),
            });
            ingested += 1;

            if lower.contains("saga-recovery") || lower.contains("rlm-offloading") {
                db.insert_strs(
                    "mechanism",
                    &[
                        "systems-lab",
                        "saga_recovery_and_rlm_offloading",
                        "state_exchange",
                        &rel_path,
                    ],
                );
                mech_class.insert(
                    "saga_recovery_and_rlm_offloading".to_string(),
                    EvidenceClass::MeasuredEvidence.as_str().to_string(),
                );
                caps.insert("cap:state_exchange".to_string());
            }
            if lower.contains("protected-eval") {
                db.insert_strs(
                    "mechanism",
                    &[
                        "systems-lab",
                        "protected_eval_isolation_boundary",
                        "capability_sandbox",
                        &rel_path,
                    ],
                );
                mech_class.insert(
                    "protected_eval_isolation_boundary".to_string(),
                    EvidenceClass::MeasuredEvidence.as_str().to_string(),
                );
            }
        }
    }
    counts.insert("systems-lab".to_string(), ingested);
}

fn ingest_campaign_repo(
    onix_root: &Path,
    out: &mut Vec<SiblingEvidenceSummary>,
    db: &mut Database,
    caps: &mut BTreeSet<String>,
    mech_class: &mut BTreeMap<String, String>,
    counts: &mut BTreeMap<String, usize>,
) {
    let camp_root = onix_root.join("campaign");
    if !camp_root.is_dir() {
        return;
    }
    let mut ingested = 0usize;
    let spec = camp_root
        .join(".cairn")
        .join("specs")
        .join("campaign")
        .join("spec.md");
    if let Ok(bytes) = fs::read(&spec) {
        let rel_path = "campaign/.cairn/specs/campaign/spec.md".to_string();
        out.push(SiblingEvidenceSummary {
            lab: "campaign".to_string(),
            rel_path: rel_path.clone(),
            sha256: sha256_hex(&bytes),
            evidence_class: EvidenceClass::LocalRepoInspection,
            kind: "cairn-spec".to_string(),
            summary: "Bounded adaptive frontier exploration, publication fence & deterministic guidance spec".to_string(),
        });
        ingested += 1;
        db.insert_strs(
            "mechanism",
            &[
                "campaign",
                "bounded_frontier_publication_fence",
                "bounded_frontier",
                &rel_path,
            ],
        );
        mech_class.insert(
            "bounded_frontier_publication_fence".to_string(),
            EvidenceClass::LocalRepoInspection.as_str().to_string(),
        );
        caps.insert("cap:bounded_frontier".to_string());
    }
    let consumers = camp_root
        .join("provenance")
        .join("generated")
        .join("consumers.json");
    if let Ok(bytes) = fs::read(&consumers) {
        let rel_path = "campaign/provenance/generated/consumers.json".to_string();
        out.push(SiblingEvidenceSummary {
            lab: "campaign".to_string(),
            rel_path,
            sha256: sha256_hex(&bytes),
            evidence_class: EvidenceClass::MeasuredEvidence,
            kind: "provenance".to_string(),
            summary: "Campaign conformance consumer pilots and deterministic transcript digests"
                .to_string(),
        });
        ingested += 1;
    }
    counts.insert("campaign".to_string(), ingested);
}

fn ingest_local_sibling_readmes(
    onix_root: &Path,
    out: &mut Vec<SiblingEvidenceSummary>,
    db: &mut Database,
    caps: &mut BTreeSet<String>,
    mech_class: &mut BTreeMap<String, String>,
    counts: &mut BTreeMap<String, usize>,
) {
    let local_repos = [
        (
            "basalt",
            "basalt_ucan_steel_dto_boundary",
            "typed_interchange",
            "cap:typed_interchange",
        ),
        (
            "kamacite",
            "kamacite_nickel_rust_steel_interchange",
            "typed_interchange",
            "cap:typed_interchange",
        ),
        (
            "trace-lab",
            "trace_lab_dive_tla_checker",
            "formal_verification",
            "cap:formal_verification",
        ),
    ];

    for (repo, mech, cap_tag, cap_flag) in local_repos {
        let readme = onix_root.join(repo).join("README.md");
        if let Ok(bytes) = fs::read(&readme) {
            let rel_path = format!("{repo}/README.md");
            let text = String::from_utf8_lossy(&bytes);
            let first_para: String = text
                .lines()
                .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                .take(2)
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(160)
                .collect();
            out.push(SiblingEvidenceSummary {
                lab: repo.to_string(),
                rel_path: rel_path.clone(),
                sha256: sha256_hex(&bytes),
                evidence_class: EvidenceClass::LocalRepoInspection,
                kind: "readme".to_string(),
                summary: first_para,
            });
            *counts.entry(repo.to_string()).or_insert(0) += 1;
            db.insert_strs("mechanism", &[repo, mech, cap_tag, &rel_path]);
            mech_class.insert(
                mech.to_string(),
                EvidenceClass::LocalRepoInspection.as_str().to_string(),
            );
            caps.insert(cap_flag.to_string());
        }
    }
}

/// Explicitly separated org-level repo capability catalog entries (NEVER measured results).
fn ingest_org_repo_catalog(
    out: &mut Vec<SiblingEvidenceSummary>,
    db: &mut Database,
    caps: &mut BTreeSet<String>,
    mech_class: &mut BTreeMap<String, String>,
) {
    let catalog: &[(&str, &str, &str, &str, &str)] = &[
        (
            "valence",
            "valence_blake3_evidence_ir",
            "evidence_ir",
            "cap:evidence_ir",
            "Evidence IR with stable BLAKE3 identities, linkage validation, and explicit non-claims (catalog pin, unmeasured)",
        ),
        (
            "aeneas",
            "aeneas_rust_formal_verification",
            "formal_verification",
            "cap:formal_verification",
            "Rust formal verification bridge for zero-check-point self-verification (catalog pin, unmeasured)",
        ),
        (
            "owi",
            "owi_rust_wasm_symbolic_analysis",
            "formal_verification",
            "cap:formal_verification",
            "Rust/Wasm symbolic analysis for sandboxed skill verification (catalog pin, unmeasured)",
        ),
        (
            "octet",
            "octet_evidence_backed_rust_checks",
            "evidence_ir",
            "cap:evidence_ir",
            "Evidence-backed Rust compliance & contract checks (catalog pin, unmeasured)",
        ),
        (
            "vein",
            "vein_cross_repo_seam_finder",
            "structural_refactoring",
            "cap:structural_refactoring",
            "Cross-repo structural similarity & earned-abstraction seam finder for skill refactoring (catalog pin, unmeasured)",
        ),
        (
            "ambient",
            "ambient_content_addressed_effects_ir",
            "typed_interchange",
            "cap:typed_interchange",
            "Content-addressed language with algebraic effects for synthesis targets (catalog pin, unmeasured)",
        ),
        (
            "inets",
            "inets_parallel_interaction_nets",
            "loop_horizon",
            "cap:loop_horizon",
            "Parallel interaction-net execution target for compositional skill graphs (catalog pin, unmeasured)",
        ),
        (
            "fabric-lab",
            "fabric_lab_heterogeneous_state_exchange",
            "state_exchange",
            "cap:state_exchange",
            "Artifact & latent-state (Delta-S) exchange across heterogeneous workers under contention/failure (catalog pin, unmeasured)",
        ),
        (
            "security-lab",
            "security_lab_adversarial_red_team",
            "capability_sandbox",
            "cap:capability_sandbox",
            "Adversarial red-teaming for self-modifying RSI loops (catalog pin, unmeasured)",
        ),
        (
            "bounded-exec",
            "bounded_exec_capability_sandbox",
            "capability_sandbox",
            "cap:capability_sandbox",
            "Capability-bounded execution sandbox for self-modifying synthesis loops (catalog pin, unmeasured)",
        ),
        (
            "cap-root",
            "cap_root_capability_attenuation",
            "capability_sandbox",
            "cap:capability_sandbox",
            "Root capability attenuation boundary for isolated tool execution (catalog pin, unmeasured)",
        ),
        (
            "hugginghub",
            "hugginghub_local_checkpoint_mirror",
            "state_exchange",
            "cap:state_exchange",
            "Self-hosted local model/checkpoint mirror across 3-Spark fleet (catalog pin, unmeasured)",
        ),
        (
            "noble-lang",
            "noble_ngraph_cert3_egglog_3_0_0_bv64_verifier",
            "noble_ngraph_cert3_egglog3",
            "cap:noble_ngraph_cert3_egglog3",
            "noble-lang @ 8ade7e1f sandboxed egglog 3.0.0 ngraph-opt worker + ngraph-cert/3 13 Lean 4.35-proved BV64 DAG rewrite verifier + EGG-CASE-01..10 fail-closed guards",
        ),
    ];

    for &(repo, mech, cap_tag, cap_flag, desc) in catalog {
        let catalog_ref = format!("org-catalog://OnixResearch/{repo}");
        out.push(SiblingEvidenceSummary {
            lab: repo.to_string(),
            rel_path: catalog_ref.clone(),
            sha256: sha256_hex(catalog_ref.as_bytes()),
            evidence_class: EvidenceClass::OrgRepoCapabilityCatalog,
            kind: "org-capability-catalog".to_string(),
            summary: desc.to_string(),
        });
        db.insert_strs("mechanism", &[repo, mech, cap_tag, &catalog_ref]);
        mech_class.insert(
            mech.to_string(),
            EvidenceClass::OrgRepoCapabilityCatalog.as_str().to_string(),
        );
        caps.insert(cap_flag.to_string());
    }
}

fn wire_cross_vault_links(db: &mut Database) {
    // Record dependency of Wave V sealed-audit hold on stale packaging state if both exist.
    if db
        .relation("claim")
        .is_some_and(|rel| rel.iter().any(|t| t[0] == "rsi_wave_v_bundle_hygiene_hold"))
    {
        db.insert_strs(
            "claim",
            &[
                "rsi_pre_x2_release_readiness_note",
                "rsi-lab",
                "continual_multitask_r2_release_readiness",
                "PENDING_CLEAN_BUNDLE",
                "negative",
                "rsi-lab/docs/vault/21-wave-v-test-time-program-synthesis-and-sealed-audit.adoc",
            ],
        );
        db.insert_strs(
            "depends_on",
            &[
                "rsi_pre_x2_release_readiness_note",
                "rsi_wave_v_bundle_hygiene_hold",
            ],
        );
    }
}

fn extract_adoc_attr(text: &str, key: &str) -> Option<String> {
    for line in text.lines().take(25) {
        if let Some(rest) = line.strip_prefix(key) {
            return Some(rest.trim().to_string());
        }
    }
    None
}

fn extract_verdict_tokens(text: &str) -> Vec<String> {
    const KNOWN_VERDICTS: &[&str] = &[
        "ADVANCE_BLIND_LOCKBOX",
        "ADVANCE",
        "STOP",
        "CLOSED",
        "HOLD_FOR_BUNDLE_HYGIENE_AND_SEALED_RUNTIME_EVAL",
        "PASS_P1_PACKAGING_HYGIENE_RESOLVED",
        "GO_ALL_FOUR_WALLS_VERIFIED_ON_RWKV7",
        "GO_ALL_FOUR_WALLS_VERIFIED",
        "GO_GROWING_BT_ORACLE_GATED",
        "GO_GEN4_OPEN_ENDED_SKILL_INDUCTION_VERIFIED",
        "GO_GEN5_TTS_PROGRAM_SYNTHESIS_VERIFIED",
        "GO_INKLING2_MINI_LIVE_GB10_VERIFIED",
        "RUST_DSL_OUTPERFORMED_LISP",
        "GO_TRIAD_INKLING2_RAW_LEAP_AND_GEN5_TTS_UNIVERSAL_100PCT",
        "LATENT_INTERFERENCE_NO_SIGNIFICANT_TRANSFER_OVER_SOLO",
        "GO_ZERO_CHK_DUAL_LANG_VERIFIED_SUITE_SATURATED_FOR_INKLING2",
        "LIVE_DIFF_REPAIR_VERIFIED_100PCT_PRECISION_WITH_ASYMMETRIC_LISP_RECALL_LOSS",
        "GROWTH_EXACT_ZERO_DRIFT_AND_SLEEP_CONSOLIDATION_IMPROVED_SYNTHESIS_AND_NLL",
        "LATENT_BRIDGE_NO_SIGNIFICANT_TRANSFER_OVER_SOLO_BRIDGE",
        "MIXED_OR_NEUTRAL_RESULTS_RECORDED",
        "TRACK_A_PROMPT_LOCKED_ROUTED_HEAD_UNIFIED_WIN_AND_TRACK_B_ACCELERATED_PARETO",
        "NO_ADVANCE",
        "FEWSHOT_TEXT_HIGHER_ACCURACY",
        "WAVE_Y8_MIXED_OR_NEGATIVE_RECORDED",
        "ADVANCE_ARCH16_QUAD_PILLAR_VERIFIED",
    ];
    let mut found = BTreeSet::new();
    for tok in KNOWN_VERDICTS {
        if text.contains(tok) {
            found.insert((*tok).to_string());
        }
    }
    found.into_iter().collect()
}

fn extract_arxiv_ids(text: &str) -> Vec<String> {
    let mut found = BTreeSet::new();
    let bytes = text.as_bytes();
    let needle = b"arXiv:";
    let mut i = 0;
    while i + needle.len() < bytes.len() {
        if &bytes[i..i + needle.len()] == needle {
            let start = i;
            let mut j = i + needle.len();
            while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'.') {
                j += 1;
            }
            if j > i + needle.len() + 4 {
                if let Ok(id) = std::str::from_utf8(&bytes[start..j]) {
                    found.insert(id.trim_end_matches('.').to_string());
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    found.into_iter().collect()
}

fn sorted_subdirs(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_path_guard_rejects_local_prefixes() {
        assert!(assert_no_host_paths("rsi-lab/docs/vault/00.adoc", "ok").is_ok());
        assert!(assert_no_host_paths("/home/user/repo", "bad").is_err());
        assert!(assert_no_host_paths("/nix/store/abc-bin", "bad").is_err());
        assert!(assert_no_host_paths("/Users/dev/x", "bad").is_err());
        assert!(assert_no_host_paths("/root/secret", "bad").is_err());
    }

    #[test]
    fn arxiv_and_verdict_extraction_works() {
        let sample = "See arXiv:2611.18856 and arXiv:2611.21885. Verdict: ADVANCE_BLIND_LOCKBOX.";
        assert_eq!(
            extract_arxiv_ids(sample),
            vec!["arXiv:2611.18856", "arXiv:2611.21885"]
        );
        let verdicts = extract_verdict_tokens(sample);
        assert!(verdicts.contains(&"ADVANCE_BLIND_LOCKBOX".to_string()));
    }
}
