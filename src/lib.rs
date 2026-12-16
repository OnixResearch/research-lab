#![forbid(unsafe_code)]

//! OnixResearch `research-lab`: Autonomous Cross-Vault Reconciliation, Contradiction
//! Detection & Hypothesis Discovery Engine via Mneme, Datalog, and Egglog.

pub mod counterfactual_rebase;
pub mod datalog;
pub mod egraph;
pub mod json;
pub mod mneme_bridge;
pub mod mneme_ingest;
pub mod onix_egglog;
pub mod rsi_gate;
pub mod rsi_publish;
pub mod sha256;

use crate::datalog::{build_reconciliation_program, Database, EvalStats};
use crate::egraph::{run_architecture_saturation, ArchitectureSaturationOutput, ExtractedHybrid};
use crate::json::JsonValue;
use crate::mneme_bridge::{
    PROVENANCE_CROSS_REPO_DATALOG, PROVENANCE_EGGLOG_EGRAPH, PROVENANCE_MNEME_NATIVE,
};
use crate::mneme_ingest::{assert_no_host_paths, ingest_all, IngestConfig, IngestResult};
use crate::sha256::sha256_hex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ReconcileOptions {
    pub ingest: IngestConfig,
    pub out_dir: PathBuf,
    pub cairn_changes_out: Option<PathBuf>,
    pub max_cairn_proposals: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankedHypothesis {
    pub hypothesis_id: String,
    pub fail_lab: String,
    pub fail_mode: String,
    pub mech_lab: String,
    pub mechanism: String,
    pub capability_tag: String,
    pub evidence_ref: String,
    pub evidence_class: String,
    pub priority_score: u64,
    pub linked_egraph_arch: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ArtifactDigest {
    pub file: String,
    pub sha256: String,
    pub bytes: usize,
}

#[derive(Debug, Clone)]
pub struct ReconcileRunSummary {
    pub vault_notes_count: usize,
    pub sibling_evidence_count: usize,
    pub mneme_live_cli_active: bool,
    pub mneme_beliefs_count: usize,
    pub mneme_conflicts_count: usize,
    pub mneme_corroborations_count: usize,
    pub mneme_extraction_candidates_count: usize,
    pub edb_facts: usize,
    pub idb_facts_derived: usize,
    pub total_facts: usize,
    pub datalog_strata: usize,
    pub datalog_iterations: usize,
    pub active_claims_count: usize,
    pub contradictions_count: usize,
    pub resolved_supersessions_count: usize,
    pub retracted_transitive_count: usize,
    pub stale_beliefs_count: usize,
    pub failure_bridges_count: usize,
    pub novel_hypotheses_count: usize,
    pub egraph_eclasses: usize,
    pub egraph_enodes: usize,
    pub egraph_iterations: usize,
    pub egraph_saturated_cleanly: bool,
    pub top_hybrids: Vec<ExtractedHybrid>,
    pub top_hypotheses: Vec<RankedHypothesis>,
    pub artifacts: Vec<ArtifactDigest>,
    pub cairn_proposals_created: Vec<String>,
}

pub(crate) fn ensure_fresh_output_dir(out_dir: &Path) -> Result<(), String> {
    if out_dir.exists() {
        let mut entries =
            fs::read_dir(out_dir).map_err(|e| format!("failed inspecting output dir: {e}"))?;
        if entries.next().is_some() {
            return Err(
                "output directory already exists and is non-empty; choose a fresh --out directory"
                    .to_string(),
            );
        }
    }
    Ok(())
}

pub(crate) fn write_hashed_artifacts(
    out_dir: &Path,
    payload_files: &[(&str, &[u8])],
    complete_body: &mut String,
) -> Result<Vec<ArtifactDigest>, String> {
    let mut artifacts = Vec::with_capacity(payload_files.len());
    for &(fname, bytes) in payload_files {
        let path = out_dir.join(fname);
        fs::write(&path, bytes).map_err(|e| format!("failed writing {fname}: {e}"))?;
        let digest = sha256_hex(bytes);
        complete_body.push_str(&format!(
            "sha256 {digest}  {fname} ({} bytes)\n",
            bytes.len()
        ));
        artifacts.push(ArtifactDigest {
            file: fname.to_string(),
            sha256: digest,
            bytes: bytes.len(),
        });
    }
    Ok(artifacts)
}

/// Execute full deterministic reconciliation, saturation, publication, and optional Cairn proposal emission.
pub fn run_reconcile(opts: &ReconcileOptions) -> Result<ReconcileRunSummary, String> {
    // Protocol guard: refuse to overwrite an existing non-empty output directory.
    ensure_fresh_output_dir(&opts.out_dir)?;

    // 1. Deterministic read-only ingestion
    let ingest = ingest_all(&opts.ingest)?;

    // 2. Semi-naive stratified Datalog fixed-point evaluation
    let program = build_reconciliation_program();
    let dl_source = program.export_dl(&ingest.edb);
    let mut materialized = ingest.edb.clone();
    let dl_stats = program
        .eval_semi_naive(&mut materialized)
        .map_err(|e| format!("Datalog stratification error: {e}"))?;

    // 3. Bridge Datalog capability tags into Egglog E-Graph equality saturation
    let mut egraph_caps = ingest.active_capabilities.clone();
    for tuple in materialized.relation_vec("novel_hypothesis") {
        if tuple.len() >= 5 {
            egraph_caps.insert(format!("cap:{}", tuple[4]));
        }
    }
    let eg_out = run_architecture_saturation(&egraph_caps);

    // 4. Rank novel cross-lab hypotheses deterministically
    let ranked_hyps = rank_novel_hypotheses(&materialized, &ingest, &eg_out);

    // 5. Render canonical JSON & Markdown reports
    let report_json = build_report_json(&ingest, &materialized, &dl_stats, &eg_out, &ranked_hyps);
    let report_json_str = report_json.to_pretty_string();
    let hypotheses_md =
        build_hypotheses_markdown(&ingest, &materialized, &dl_stats, &eg_out, &ranked_hyps);

    // 6. Fail-closed host-local path hygiene verification on ALL outputs before touching disk
    assert_no_host_paths(&report_json_str, "RECONCILIATION_AND_HYPOTHESES.json")?;
    assert_no_host_paths(&hypotheses_md, "HYPOTHESES.md")?;
    assert_no_host_paths(&dl_source, "datalog_facts.dl")?;
    assert_no_host_paths(&eg_out.egglog_source, "egglog_rules.egg")?;

    // 7. Create output directory and publish artifacts with `COMPLETE` strictly last
    fs::create_dir_all(&opts.out_dir)
        .map_err(|e| format!("failed creating output directory: {e}"))?;

    let payload_files = [
        (
            "RECONCILIATION_AND_HYPOTHESES.json",
            report_json_str.as_bytes(),
        ),
        ("HYPOTHESES.md", hypotheses_md.as_bytes()),
        ("datalog_facts.dl", dl_source.as_bytes()),
        ("egglog_rules.egg", eg_out.egglog_source.as_bytes()),
    ];

    let mut complete_body = String::from("status: COMPLETE\nschema: research-lab.reconcile.v1\n");
    let artifacts = write_hashed_artifacts(&opts.out_dir, &payload_files, &mut complete_body)?;

    assert_no_host_paths(&complete_body, "COMPLETE")?;
    fs::write(opts.out_dir.join("COMPLETE"), complete_body.as_bytes())
        .map_err(|e| format!("failed writing COMPLETE marker: {e}"))?;

    // 8. Optional Cairn change proposal generation for top cross-lab hypotheses
    let mut cairn_proposals_created = Vec::new();
    if let Some(changes_dir) = &opts.cairn_changes_out {
        cairn_proposals_created = emit_cairn_proposals(
            changes_dir,
            &ranked_hyps,
            &eg_out.extracted_hybrids,
            opts.max_cairn_proposals,
        )?;
    }

    Ok(ReconcileRunSummary {
        vault_notes_count: ingest.vault_notes.len(),
        sibling_evidence_count: ingest.sibling_evidence.len(),
        mneme_live_cli_active: ingest.mneme_bridge.live_cli_active,
        mneme_beliefs_count: ingest.mneme_bridge.beliefs.len(),
        mneme_conflicts_count: ingest.mneme_bridge.conflicts.len(),
        mneme_corroborations_count: ingest.mneme_bridge.corroborations.len(),
        mneme_extraction_candidates_count: ingest.mneme_bridge.total_extraction_candidates,
        edb_facts: dl_stats.edb_facts,
        idb_facts_derived: dl_stats.idb_facts_derived,
        total_facts: dl_stats.total_facts,
        datalog_strata: dl_stats.strata_count,
        datalog_iterations: dl_stats.total_iterations,
        active_claims_count: materialized.relation_count("active_claim"),
        contradictions_count: materialized.relation_count("contradiction_pair"),
        resolved_supersessions_count: materialized.relation_count("resolved_supersession"),
        retracted_transitive_count: materialized.relation_count("retracted_transitive"),
        stale_beliefs_count: materialized.relation_count("stale_belief"),
        failure_bridges_count: materialized.relation_count("failure_bridge"),
        novel_hypotheses_count: ranked_hyps.len(),
        egraph_eclasses: eg_out.stats.eclasses,
        egraph_enodes: eg_out.stats.enodes,
        egraph_iterations: eg_out.stats.iterations,
        egraph_saturated_cleanly: eg_out.stats.saturated_cleanly,
        top_hybrids: eg_out.extracted_hybrids,
        top_hypotheses: ranked_hyps,
        artifacts,
        cairn_proposals_created,
    })
}

fn rank_novel_hypotheses(
    db: &Database,
    ingest: &IngestResult,
    eg_out: &ArchitectureSaturationOutput,
) -> Vec<RankedHypothesis> {
    let mut ranked = Vec::new();
    for tuple in db.relation_vec("novel_hypothesis") {
        if tuple.len() < 6 {
            continue;
        }
        let fail_lab = &tuple[0];
        let fail_mode = &tuple[1];
        let mech_lab = &tuple[2];
        let mechanism = &tuple[3];
        let cap_tag = &tuple[4];
        let evidence_ref = &tuple[5];

        let ev_class = ingest
            .mechanism_evidence_class
            .get(mechanism)
            .cloned()
            .unwrap_or_else(|| "vault_note".to_string());

        // Transparent, strictly deterministic ranking score favoring independently measured evidence first.
        let class_weight: u64 = match ev_class.as_str() {
            "measured_evidence" => 100,
            "vault_note" => 85,
            "local_repo_inspection" => 70,
            "org_repo_capability_catalog" => 50,
            _ => 40,
        };

        let cap_key = format!("cap:{cap_tag}");
        let linked = eg_out
            .extracted_hybrids
            .iter()
            .find(|h| h.supporting_facts.contains(&cap_key));
        let egraph_bonus = linked.map_or(0, |h| h.cost_saving.min(60));
        let priority_score = class_weight + egraph_bonus;

        let slug_src = format!("{fail_lab}:{fail_mode}->{mech_lab}:{mechanism}");
        let short_hash = &sha256_hex(slug_src.as_bytes())[..8];
        let hypothesis_id = format!("hyp-{cap_tag}-{short_hash}");

        ranked.push(RankedHypothesis {
            hypothesis_id,
            fail_lab: fail_lab.clone(),
            fail_mode: fail_mode.clone(),
            mech_lab: mech_lab.clone(),
            mechanism: mechanism.clone(),
            capability_tag: cap_tag.clone(),
            evidence_ref: evidence_ref.clone(),
            evidence_class: ev_class,
            priority_score,
            linked_egraph_arch: linked.map(|h| h.extracted_sexpr.clone()),
        });
    }

    ranked.sort_by(|a, b| {
        b.priority_score
            .cmp(&a.priority_score)
            .then_with(|| a.fail_mode.cmp(&b.fail_mode))
            .then_with(|| a.mechanism.cmp(&b.mechanism))
    });
    ranked
}

fn build_report_json(
    ingest: &IngestResult,
    db: &Database,
    dl_stats: &EvalStats,
    eg_out: &ArchitectureSaturationOutput,
    ranked_hyps: &[RankedHypothesis],
) -> JsonValue {
    let mut root = BTreeMap::new();
    root.insert(
        "schema".to_string(),
        JsonValue::Str("research-lab.reconcile-report.v1".to_string()),
    );
    root.insert(
        "cairn_spec_id".to_string(),
        JsonValue::Str("vault-reconciler-v1".to_string()),
    );

    // Non-claims & protocol boundaries
    let mut protocol = BTreeMap::new();
    protocol.insert("default_off".to_string(), JsonValue::Bool(true));
    protocol.insert(
        "read_only_sibling_inputs".to_string(),
        JsonValue::Bool(true),
    );
    protocol.insert(
        "host_local_paths_forbidden".to_string(),
        JsonValue::Bool(true),
    );
    protocol.insert("zero_external_crates".to_string(), JsonValue::Bool(true));
    protocol.insert("forbid_unsafe_code".to_string(), JsonValue::Bool(true));
    protocol.insert(
        "non_claim".to_string(),
        JsonValue::Str(
            "Cross-lab hypotheses and org_repo_capability_catalog bridges are discovery inputs for named consumers, not executed experiments or adoption authority."
                .to_string(),
        ),
    );
    root.insert("protocol".to_string(), JsonValue::Object(protocol));

    // Mneme workspace metadata
    let mut mneme_obj = BTreeMap::new();
    mneme_obj.insert(
        "mode".to_string(),
        JsonValue::Str(ingest.mneme.mode.clone()),
    );
    mneme_obj.insert(
        "revision".to_string(),
        ingest
            .mneme
            .revision
            .as_ref()
            .map_or(JsonValue::Null, |s| JsonValue::Str(s.clone())),
    );
    mneme_obj.insert(
        "manifest_digest".to_string(),
        ingest
            .mneme
            .manifest_digest
            .as_ref()
            .map_or(JsonValue::Null, |s| JsonValue::Str(s.clone())),
    );
    mneme_obj.insert(
        "record_count".to_string(),
        ingest
            .mneme
            .record_count
            .map_or(JsonValue::Null, JsonValue::Int),
    );
    mneme_obj.insert(
        "blob_count".to_string(),
        ingest
            .mneme
            .blob_count
            .map_or(JsonValue::Null, JsonValue::Int),
    );
    mneme_obj.insert(
        "sequence".to_string(),
        ingest
            .mneme
            .sequence
            .map_or(JsonValue::Null, JsonValue::Int),
    );
    mneme_obj.insert(
        "working_doc_count".to_string(),
        JsonValue::Int(ingest.mneme.working_doc_count as i64),
    );
    root.insert("mneme_workspace".to_string(), JsonValue::Object(mneme_obj));

    // Real `mneme` CLI Backend Bridge (native mneme-core / mneme-memory / mneme-datalog outputs)
    root.insert(
        "mneme_bridge".to_string(),
        build_mneme_bridge_json(&ingest.mneme_bridge),
    );

    // Explicit provenance separation: live Mneme native vs research-lab cross-repo Datalog vs Egglog e-graph
    let mut prov = BTreeMap::new();
    let mut mneme_prov = BTreeMap::new();
    mneme_prov.insert(
        "engine".to_string(),
        JsonValue::Str(PROVENANCE_MNEME_NATIVE.to_string()),
    );
    mneme_prov.insert(
        "owns".to_string(),
        JsonValue::Str(
            "Workspace ledger status/snapshot, committed document extraction candidates, native belief views, native conflict detection, and root-source corroboration via real `mneme` CLI".to_string(),
        ),
    );
    mneme_prov.insert(
        "live_cli_active".to_string(),
        JsonValue::Bool(ingest.mneme_bridge.live_cli_active),
    );
    mneme_prov.insert(
        "records_count".to_string(),
        JsonValue::Int(ingest.mneme_bridge.snapshot_records.len() as i64),
    );
    mneme_prov.insert(
        "beliefs_count".to_string(),
        JsonValue::Int(ingest.mneme_bridge.beliefs.len() as i64),
    );
    mneme_prov.insert(
        "conflicts_count".to_string(),
        JsonValue::Int(ingest.mneme_bridge.conflicts.len() as i64),
    );
    mneme_prov.insert(
        "corroborations_count".to_string(),
        JsonValue::Int(ingest.mneme_bridge.corroborations.len() as i64),
    );
    mneme_prov.insert(
        "document_extraction_candidates_count".to_string(),
        JsonValue::Int(ingest.mneme_bridge.total_extraction_candidates as i64),
    );
    prov.insert("mneme_native".to_string(), JsonValue::Object(mneme_prov));

    let mut cross_repo_prov = BTreeMap::new();
    cross_repo_prov.insert(
        "engine".to_string(),
        JsonValue::Str(PROVENANCE_CROSS_REPO_DATALOG.to_string()),
    );
    cross_repo_prov.insert(
        "owns".to_string(),
        JsonValue::Str(
            "Multi-repo vault & sibling-lab evidence ingestion, cross-repo contradiction/supersession/retraction graphs, and failure-mode-to-mechanism bridging".to_string(),
        ),
    );
    cross_repo_prov.insert(
        "active_claims_count".to_string(),
        JsonValue::Int(db.relation_count("active_claim") as i64),
    );
    cross_repo_prov.insert(
        "cross_repo_contradictions_count".to_string(),
        JsonValue::Int(db.relation_count("contradiction_pair") as i64),
    );
    cross_repo_prov.insert(
        "novel_hypotheses_count".to_string(),
        JsonValue::Int(ranked_hyps.len() as i64),
    );
    prov.insert(
        "cross_repo_reconciliation".to_string(),
        JsonValue::Object(cross_repo_prov),
    );

    let mut egglog_prov = BTreeMap::new();
    egglog_prov.insert(
        "engine".to_string(),
        JsonValue::Str(PROVENANCE_EGGLOG_EGRAPH.to_string()),
    );
    egglog_prov.insert(
        "owns".to_string(),
        JsonValue::Str(
            "Egglog e-graph equality saturation over verified empirical architectural laws and minimal-cost hybrid extraction feeding Cairn proposals".to_string(),
        ),
    );
    egglog_prov.insert(
        "extracted_hybrids_count".to_string(),
        JsonValue::Int(eg_out.extracted_hybrids.len() as i64),
    );
    egglog_prov.insert(
        "eclasses".to_string(),
        JsonValue::Int(eg_out.stats.eclasses as i64),
    );
    egglog_prov.insert(
        "enodes".to_string(),
        JsonValue::Int(eg_out.stats.enodes as i64),
    );
    prov.insert(
        "egglog_saturation".to_string(),
        JsonValue::Object(egglog_prov),
    );
    root.insert(
        "provenance_attribution".to_string(),
        JsonValue::Object(prov),
    );

    // Ingestion summary
    let mut ingest_obj = BTreeMap::new();
    ingest_obj.insert(
        "vault_notes_count".to_string(),
        JsonValue::Int(ingest.vault_notes.len() as i64),
    );
    ingest_obj.insert(
        "sibling_evidence_count".to_string(),
        JsonValue::Int(ingest.sibling_evidence.len() as i64),
    );
    let mut per_lab = BTreeMap::new();
    for (lab, cnt) in &ingest.lab_artifact_counts {
        per_lab.insert(lab.clone(), JsonValue::Int(*cnt as i64));
    }
    ingest_obj.insert(
        "per_lab_ingested_files".to_string(),
        JsonValue::Object(per_lab),
    );
    let notes_arr: Vec<JsonValue> = ingest
        .vault_notes
        .iter()
        .map(|n| {
            let mut m = BTreeMap::new();
            m.insert("rel_path".to_string(), JsonValue::Str(n.rel_path.clone()));
            m.insert("sha256".to_string(), JsonValue::Str(n.sha256.clone()));
            m.insert("byte_len".to_string(), JsonValue::Int(n.byte_len as i64));
            m.insert("title".to_string(), JsonValue::Str(n.title.clone()));
            m.insert(
                "verdicts".to_string(),
                JsonValue::Array(n.verdicts.iter().cloned().map(JsonValue::Str).collect()),
            );
            m.insert(
                "papers".to_string(),
                JsonValue::Array(n.papers.iter().cloned().map(JsonValue::Str).collect()),
            );
            JsonValue::Object(m)
        })
        .collect();
    ingest_obj.insert("vault_notes".to_string(), JsonValue::Array(notes_arr));

    let sib_arr: Vec<JsonValue> = ingest
        .sibling_evidence
        .iter()
        .map(|s| {
            let mut m = BTreeMap::new();
            m.insert("lab".to_string(), JsonValue::Str(s.lab.clone()));
            m.insert("rel_path".to_string(), JsonValue::Str(s.rel_path.clone()));
            m.insert("sha256".to_string(), JsonValue::Str(s.sha256.clone()));
            m.insert(
                "evidence_class".to_string(),
                JsonValue::Str(s.evidence_class.as_str().to_string()),
            );
            m.insert("kind".to_string(), JsonValue::Str(s.kind.clone()));
            m.insert("summary".to_string(), JsonValue::Str(s.summary.clone()));
            JsonValue::Object(m)
        })
        .collect();
    ingest_obj.insert("sibling_evidence".to_string(), JsonValue::Array(sib_arr));
    root.insert("ingestion".to_string(), JsonValue::Object(ingest_obj));

    // Datalog reconciliation summary
    let mut dl_obj = BTreeMap::new();
    dl_obj.insert(
        "strata_count".to_string(),
        JsonValue::Int(dl_stats.strata_count as i64),
    );
    dl_obj.insert(
        "total_iterations".to_string(),
        JsonValue::Int(dl_stats.total_iterations as i64),
    );
    dl_obj.insert(
        "rule_firings".to_string(),
        JsonValue::Int(dl_stats.rule_firings as i64),
    );
    dl_obj.insert(
        "edb_facts".to_string(),
        JsonValue::Int(dl_stats.edb_facts as i64),
    );
    dl_obj.insert(
        "idb_facts_derived".to_string(),
        JsonValue::Int(dl_stats.idb_facts_derived as i64),
    );
    dl_obj.insert(
        "total_facts".to_string(),
        JsonValue::Int(dl_stats.total_facts as i64),
    );

    dl_obj.insert(
        "active_claims".to_string(),
        tuples_to_json(
            &db.relation_vec("active_claim"),
            &[
                "claim_id",
                "lab",
                "topic",
                "verdict",
                "polarity",
                "evidence_ref",
            ],
        ),
    );
    dl_obj.insert(
        "contradiction_pairs".to_string(),
        tuples_to_json(
            &db.relation_vec("contradiction_pair"),
            &["topic", "claim_a", "verdict_a", "claim_b", "verdict_b"],
        ),
    );
    dl_obj.insert(
        "resolved_supersessions".to_string(),
        tuples_to_json(
            &db.relation_vec("resolved_supersession"),
            &[
                "topic",
                "old_claim",
                "old_verdict",
                "new_claim",
                "new_verdict",
            ],
        ),
    );
    dl_obj.insert(
        "retracted_transitive".to_string(),
        tuples_to_json(
            &db.relation_vec("retracted_transitive"),
            &["entity_id", "retraction_root"],
        ),
    );
    dl_obj.insert(
        "stale_beliefs".to_string(),
        tuples_to_json(
            &db.relation_vec("stale_belief"),
            &["claim_id", "lab", "topic", "root_cause", "evidence_ref"],
        ),
    );
    dl_obj.insert(
        "failure_bridges".to_string(),
        tuples_to_json(
            &db.relation_vec("failure_bridge"),
            &[
                "fail_lab",
                "fail_mode",
                "mech_lab",
                "mechanism",
                "evidence_ref",
            ],
        ),
    );
    root.insert("datalog".to_string(), JsonValue::Object(dl_obj));

    // Egglog saturation & extraction summary
    let mut eg_obj = BTreeMap::new();
    eg_obj.insert(
        "iterations".to_string(),
        JsonValue::Int(eg_out.stats.iterations as i64),
    );
    eg_obj.insert(
        "saturated_cleanly".to_string(),
        JsonValue::Bool(eg_out.stats.saturated_cleanly),
    );
    eg_obj.insert(
        "rules_fired".to_string(),
        JsonValue::Int(eg_out.stats.rules_fired as i64),
    );
    eg_obj.insert(
        "unions_performed".to_string(),
        JsonValue::Int(eg_out.stats.unions_performed as i64),
    );
    eg_obj.insert(
        "eclasses".to_string(),
        JsonValue::Int(eg_out.stats.eclasses as i64),
    );
    eg_obj.insert(
        "enodes".to_string(),
        JsonValue::Int(eg_out.stats.enodes as i64),
    );

    let hybrids_arr: Vec<JsonValue> = eg_out
        .extracted_hybrids
        .iter()
        .map(|h| {
            let mut m = BTreeMap::new();
            m.insert(
                "candidate_id".to_string(),
                JsonValue::Str(h.candidate_id.clone()),
            );
            m.insert("label".to_string(), JsonValue::Str(h.label.clone()));
            m.insert(
                "initial_sexpr".to_string(),
                JsonValue::Str(h.initial_sexpr.clone()),
            );
            m.insert(
                "extracted_sexpr".to_string(),
                JsonValue::Str(h.extracted_sexpr.clone()),
            );
            m.insert(
                "initial_cost".to_string(),
                JsonValue::Int(h.initial_cost as i64),
            );
            m.insert(
                "extracted_cost".to_string(),
                JsonValue::Int(h.extracted_cost as i64),
            );
            m.insert(
                "cost_saving".to_string(),
                JsonValue::Int(h.cost_saving as i64),
            );
            m.insert("eclass_id".to_string(), JsonValue::Int(h.eclass_id as i64));
            m.insert(
                "supporting_facts".to_string(),
                JsonValue::Array(
                    h.supporting_facts
                        .iter()
                        .cloned()
                        .map(JsonValue::Str)
                        .collect(),
                ),
            );
            JsonValue::Object(m)
        })
        .collect();
    eg_obj.insert(
        "provenance_engine".to_string(),
        JsonValue::Str(PROVENANCE_EGGLOG_EGRAPH.to_string()),
    );
    eg_obj.insert(
        "extracted_hybrids".to_string(),
        JsonValue::Array(hybrids_arr),
    );
    root.insert("egglog".to_string(), JsonValue::Object(eg_obj));

    // Ranked novel hypotheses
    let hyps_arr: Vec<JsonValue> = ranked_hyps
        .iter()
        .map(|h| {
            let mut m = BTreeMap::new();
            m.insert(
                "hypothesis_id".to_string(),
                JsonValue::Str(h.hypothesis_id.clone()),
            );
            m.insert("fail_lab".to_string(), JsonValue::Str(h.fail_lab.clone()));
            m.insert("fail_mode".to_string(), JsonValue::Str(h.fail_mode.clone()));
            m.insert("mech_lab".to_string(), JsonValue::Str(h.mech_lab.clone()));
            m.insert("mechanism".to_string(), JsonValue::Str(h.mechanism.clone()));
            m.insert(
                "capability_tag".to_string(),
                JsonValue::Str(h.capability_tag.clone()),
            );
            m.insert(
                "evidence_ref".to_string(),
                JsonValue::Str(h.evidence_ref.clone()),
            );
            m.insert(
                "evidence_class".to_string(),
                JsonValue::Str(h.evidence_class.clone()),
            );
            m.insert(
                "priority_score".to_string(),
                JsonValue::Int(h.priority_score as i64),
            );
            m.insert(
                "linked_egraph_arch".to_string(),
                h.linked_egraph_arch
                    .as_ref()
                    .map_or(JsonValue::Null, |s| JsonValue::Str(s.clone())),
            );
            JsonValue::Object(m)
        })
        .collect();
    root.insert("ranked_hypotheses".to_string(), JsonValue::Array(hyps_arr));

    JsonValue::Object(root)
}

fn build_mneme_bridge_json(bridge: &crate::mneme_bridge::MnemeBridgeReport) -> JsonValue {
    let mut m = BTreeMap::new();
    m.insert("mode".to_string(), JsonValue::Str(bridge.mode.clone()));
    m.insert(
        "live_cli_active".to_string(),
        JsonValue::Bool(bridge.live_cli_active),
    );
    m.insert(
        "provenance_engine".to_string(),
        JsonValue::Str(bridge.provenance_engine.clone()),
    );
    m.insert(
        "revision".to_string(),
        bridge
            .revision
            .as_ref()
            .map_or(JsonValue::Null, |s| JsonValue::Str(s.clone())),
    );
    m.insert(
        "manifest_digest".to_string(),
        bridge
            .manifest_digest
            .as_ref()
            .map_or(JsonValue::Null, |s| JsonValue::Str(s.clone())),
    );
    m.insert(
        "record_count".to_string(),
        bridge.record_count.map_or(JsonValue::Null, JsonValue::Int),
    );
    m.insert(
        "blob_count".to_string(),
        bridge.blob_count.map_or(JsonValue::Null, JsonValue::Int),
    );
    m.insert(
        "sequence".to_string(),
        bridge.sequence.map_or(JsonValue::Null, JsonValue::Int),
    );
    m.insert(
        "eligibility_generation".to_string(),
        bridge
            .eligibility_generation
            .map_or(JsonValue::Null, JsonValue::Int),
    );
    m.insert(
        "pending_publications".to_string(),
        bridge
            .pending_publications
            .map_or(JsonValue::Null, JsonValue::Int),
    );
    m.insert(
        "queried_scopes".to_string(),
        JsonValue::Array(
            bridge
                .queried_scopes
                .iter()
                .cloned()
                .map(JsonValue::Str)
                .collect(),
        ),
    );
    m.insert(
        "queried_at".to_string(),
        bridge
            .queried_at
            .as_ref()
            .map_or(JsonValue::Null, |s| JsonValue::Str(s.clone())),
    );
    m.insert(
        "commands_invoked".to_string(),
        JsonValue::Array(
            bridge
                .commands_invoked
                .iter()
                .cloned()
                .map(JsonValue::Str)
                .collect(),
        ),
    );
    let mut kind_counts = BTreeMap::new();
    for (k, v) in &bridge.record_kind_counts {
        kind_counts.insert(k.clone(), JsonValue::Int(*v as i64));
    }
    m.insert(
        "record_kind_counts".to_string(),
        JsonValue::Object(kind_counts),
    );

    let beliefs_arr: Vec<JsonValue> = bridge
        .beliefs
        .iter()
        .map(|b| {
            let mut bm = BTreeMap::new();
            bm.insert("record_id".to_string(), JsonValue::Str(b.record_id.clone()));
            bm.insert("subject".to_string(), JsonValue::Str(b.subject.clone()));
            bm.insert("predicate".to_string(), JsonValue::Str(b.predicate.clone()));
            bm.insert(
                "value_summary".to_string(),
                JsonValue::Str(b.value_summary.clone()),
            );
            bm.insert("stance".to_string(), JsonValue::Str(b.stance.clone()));
            bm.insert("lifecycle".to_string(), JsonValue::Str(b.lifecycle.clone()));
            bm.insert("scope".to_string(), JsonValue::Str(b.scope.clone()));
            bm.insert(
                "evidence_count".to_string(),
                JsonValue::Int(b.evidence_count as i64),
            );
            bm.insert(
                "superseded_by".to_string(),
                b.superseded_by
                    .as_ref()
                    .map_or(JsonValue::Null, |s| JsonValue::Str(s.clone())),
            );
            bm.insert(
                "provenance_engine".to_string(),
                JsonValue::Str(b.provenance_engine.clone()),
            );
            JsonValue::Object(bm)
        })
        .collect();
    m.insert("beliefs".to_string(), JsonValue::Array(beliefs_arr));

    let conflicts_arr: Vec<JsonValue> = bridge
        .conflicts
        .iter()
        .map(|c| {
            let mut cm = BTreeMap::new();
            cm.insert("scope".to_string(), JsonValue::Str(c.scope.clone()));
            cm.insert("subject".to_string(), JsonValue::Str(c.subject.clone()));
            cm.insert("predicate".to_string(), JsonValue::Str(c.predicate.clone()));
            cm.insert(
                "assertion_ids".to_string(),
                JsonValue::Array(
                    c.assertion_ids
                        .iter()
                        .cloned()
                        .map(JsonValue::Str)
                        .collect(),
                ),
            );
            cm.insert(
                "stances".to_string(),
                JsonValue::Array(c.stances.iter().cloned().map(JsonValue::Str).collect()),
            );
            cm.insert(
                "provenance_engine".to_string(),
                JsonValue::Str(c.provenance_engine.clone()),
            );
            JsonValue::Object(cm)
        })
        .collect();
    m.insert("conflicts".to_string(), JsonValue::Array(conflicts_arr));

    let corrob_arr: Vec<JsonValue> = bridge
        .corroborations
        .iter()
        .map(|cor| {
            let mut cm = BTreeMap::new();
            cm.insert(
                "assertion_id".to_string(),
                JsonValue::Str(cor.assertion_id.clone()),
            );
            cm.insert(
                "independent_supports".to_string(),
                JsonValue::Int(cor.independent_supports),
            );
            cm.insert(
                "shared_ancestry".to_string(),
                JsonValue::Bool(cor.shared_ancestry),
            );
            cm.insert(
                "root_count".to_string(),
                JsonValue::Int(cor.root_count as i64),
            );
            cm.insert(
                "provenance_engine".to_string(),
                JsonValue::Str(cor.provenance_engine.clone()),
            );
            JsonValue::Object(cm)
        })
        .collect();
    m.insert("corroborations".to_string(), JsonValue::Array(corrob_arr));

    let extracts_arr: Vec<JsonValue> = bridge
        .document_extracts
        .iter()
        .map(|ext| {
            let mut em = BTreeMap::new();
            em.insert(
                "record_id".to_string(),
                JsonValue::Str(ext.record_id.clone()),
            );
            em.insert(
                "origin_path".to_string(),
                JsonValue::Str(ext.origin_path.clone()),
            );
            em.insert(
                "candidate_count".to_string(),
                JsonValue::Int(ext.candidate_count as i64),
            );
            em.insert(
                "provenance_engine".to_string(),
                JsonValue::Str(ext.provenance_engine.clone()),
            );
            JsonValue::Object(em)
        })
        .collect();
    m.insert(
        "document_extracts".to_string(),
        JsonValue::Array(extracts_arr),
    );
    m.insert(
        "total_extraction_candidates".to_string(),
        JsonValue::Int(bridge.total_extraction_candidates as i64),
    );

    JsonValue::Object(m)
}

fn tuples_to_json(tuples: &[Vec<String>], keys: &[&str]) -> JsonValue {
    let arr: Vec<JsonValue> = tuples
        .iter()
        .map(|row| {
            let mut m = BTreeMap::new();
            for (k, v) in keys.iter().zip(row.iter()) {
                m.insert((*k).to_string(), JsonValue::Str(v.clone()));
            }
            JsonValue::Object(m)
        })
        .collect();
    JsonValue::Array(arr)
}

fn build_hypotheses_markdown(
    ingest: &IngestResult,
    db: &Database,
    dl_stats: &EvalStats,
    eg_out: &ArchitectureSaturationOutput,
    ranked_hyps: &[RankedHypothesis],
) -> String {
    let mut md = String::new();
    md.push_str("# Cross-Vault Reconciliation & Hypothesis Discovery Report\n\n");
    md.push_str("- **Engine:** `OnixResearch/research-lab` (`vault-reconciler-v1`, `#![forbid(unsafe_code)]`, zero external crates)\n");
    md.push_str(&format!(
        "- **Mneme mode:** `{}` (live CLI active: `{}`)",
        ingest.mneme.mode, ingest.mneme_bridge.live_cli_active
    ));
    if let Some(rev) = &ingest.mneme.revision {
        md.push_str(&format!(" — revision `{rev}`"));
        if let Some(cnt) = ingest.mneme.record_count {
            md.push_str(&format!(", `{cnt}` committed records"));
        }
    }
    md.push('\n');
    if !ingest.mneme_bridge.commands_invoked.is_empty() {
        md.push_str(&format!(
            "- **Live Mneme CLI (`mneme-core` / `mneme-memory` / `mneme-datalog`):** `{}` beliefs, `{}` conflicts, `{}` corroborations, `{}` document extracts (`{}` revision-pinned candidates) via `[{}]`\n",
            ingest.mneme_bridge.beliefs.len(),
            ingest.mneme_bridge.conflicts.len(),
            ingest.mneme_bridge.corroborations.len(),
            ingest.mneme_bridge.document_extracts.len(),
            ingest.mneme_bridge.total_extraction_candidates,
            ingest.mneme_bridge.commands_invoked.join(", ")
        ));
    }
    md.push_str(&format!(
        "- **Ingested corpus:** `{}` `rsi-lab` vault `.adoc` notes, `{}` sibling-lab evidence / repo records\n",
        ingest.vault_notes.len(),
        ingest.sibling_evidence.len()
    ));
    md.push_str(&format!(
        "- **Datalog fixpoint:** `{}` EDB facts -> `{}` IDB facts derived (`{}` total across `{}` strata in `{}` iterations, `{}` rule firings)\n",
        dl_stats.edb_facts,
        dl_stats.idb_facts_derived,
        dl_stats.total_facts,
        dl_stats.strata_count,
        dl_stats.total_iterations,
        dl_stats.rule_firings
    ));
    md.push_str(&format!(
        "- **Egglog saturation:** `{}` e-classes, `{}` e-nodes, `{}` iterations (clean fixpoint: `{}`), `{}` unions\n\n",
        eg_out.stats.eclasses,
        eg_out.stats.enodes,
        eg_out.stats.iterations,
        eg_out.stats.saturated_cleanly,
        eg_out.stats.unions_performed
    ));

    md.push_str("> **Protocol Non-Claim:** Entries tagged `org_repo_capability_catalog` or `local_repo_inspection` are unmeasured capability bridges, strictly distinct from `measured_evidence` and `vault_note` receipts.\n\n");

    // Section 0: Explicit Engine Provenance Attribution
    md.push_str("## 0. Provenance Separation (Live Mneme CLI vs. Cross-Repo Reconciliation vs. Egglog Saturation)\n\n");
    md.push_str("| Layer | Engine / Source | Owned Outputs in This Run |\n");
    md.push_str("| --- | --- | --- |\n");
    md.push_str(&format!(
        "| **Native Mneme Backend** | `mneme_native_cli` (`mneme-core` / `mneme-memory` / `mneme-datalog`) | `live_cli_active={}`, `{}` committed records, `{}` native beliefs, `{}` native conflicts, `{}` corroborations, `{}` document extraction candidates |\n",
        ingest.mneme_bridge.live_cli_active,
        ingest.mneme_bridge.snapshot_records.len(),
        ingest.mneme_bridge.beliefs.len(),
        ingest.mneme_bridge.conflicts.len(),
        ingest.mneme_bridge.corroborations.len(),
        ingest.mneme_bridge.total_extraction_candidates
    ));
    md.push_str(&format!(
        "| **Cross-Repo Reconciliation** | `research_lab_cross_repo_datalog` (`rsi-lab` + sibling Onix repos) | `{}` active claims, `{}` cross-repo contradictions, `{}` resolved supersessions, `{}` failure bridges, `{}` novel hypotheses |\n",
        db.relation_count("active_claim"),
        db.relation_count("contradiction_pair"),
        db.relation_count("resolved_supersession"),
        db.relation_count("failure_bridge"),
        ranked_hyps.len()
    ));
    md.push_str(&format!(
        "| **Architecture Saturation** | `research_lab_egglog_egraph` (Egglog e-graph + Cairn proposals) | `{}` e-classes, `{}` e-nodes, `{}` minimal-cost extracted hybrid architectures |\n\n",
        eg_out.stats.eclasses,
        eg_out.stats.enodes,
        eg_out.extracted_hybrids.len()
    ));

    // Section 1: Contradictions, Supersessions, Retractions & Stale Beliefs
    md.push_str("## 1. Datalog Reconciliation Findings\n\n");

    let contradictions = db.relation_vec("contradiction_pair");
    md.push_str(&format!(
        "### Active Cross-Lab Contradictions (`{}`)\n\n",
        contradictions.len()
    ));
    if contradictions.is_empty() {
        md.push_str("_None detected._\n\n");
    } else {
        md.push_str(
            "| Topic | Claim A (Positive) | Verdict A | Claim B (Negative) | Verdict B |\n",
        );
        md.push_str("| --- | --- | --- | --- | --- |\n");
        for c in &contradictions {
            md.push_str(&format!(
                "| `{}` | `{}` | `{}` | `{}` | `{}` |\n",
                c[0], c[1], c[2], c[3], c[4]
            ));
        }
        md.push('\n');
    }

    let supersessions = db.relation_vec("resolved_supersession");
    md.push_str(&format!(
        "### Resolved Temporal Supersessions (`{}`)\n\n",
        supersessions.len()
    ));
    if supersessions.is_empty() {
        md.push_str("_None detected._\n\n");
    } else {
        md.push_str(
            "| Topic | Superseded Claim | Old Verdict | Active Replacement | New Verdict |\n",
        );
        md.push_str("| --- | --- | --- | --- | --- |\n");
        for s in &supersessions {
            md.push_str(&format!(
                "| `{}` | `{}` | `{}` | `{}` | `{}` |\n",
                s[0], s[1], s[2], s[3], s[4]
            ));
        }
        md.push('\n');
    }

    let retractions = db.relation_vec("retracted_transitive");
    let stale = db.relation_vec("stale_belief");
    md.push_str(&format!(
        "### Transitive Retractions (`{}`) & Stale Beliefs (`{}`)\n\n",
        retractions.len(),
        stale.len()
    ));
    if !stale.is_empty() {
        md.push_str("| Stale Claim | Lab | Topic | Retracted/Superseded Root | Evidence Ref |\n");
        md.push_str("| --- | --- | --- | --- | --- |\n");
        for st in &stale {
            md.push_str(&format!(
                "| `{}` | `{}` | `{}` | `{}` | `{}` |\n",
                st[0], st[1], st[2], st[3], st[4]
            ));
        }
        md.push('\n');
    }

    // Section 2: Egglog Extracted Hybrid Architectures
    md.push_str("## 2. Egglog Minimal-Cost Extracted Hybrid Architectures\n\n");
    md.push_str("| Rank | Candidate | Initial Cost | Extracted Cost | Saving | Extracted Canonical Term |\n");
    md.push_str("| ---: | --- | ---: | ---: | ---: | --- |\n");
    for (idx, h) in eg_out.extracted_hybrids.iter().enumerate() {
        md.push_str(&format!(
            "| {} | `{}` | {} | {} | -{} | `{}` |\n",
            idx + 1,
            h.candidate_id,
            h.initial_cost,
            h.extracted_cost,
            h.cost_saving,
            h.extracted_sexpr
        ));
    }
    md.push('\n');

    // Section 3: Top Ranked Cross-Lab Hypotheses
    md.push_str(&format!(
        "## 3. Top Ranked Cross-Lab Novel Hypotheses (`{}` Total)\n\n",
        ranked_hyps.len()
    ));
    md.push_str("| Rank | Hypothesis ID | Score | Evidence Class | Failure (`Lab:Mode`) | Bridged Mechanism (`Lab:Mech`) | Provenance Ref |\n");
    md.push_str("| ---: | --- | ---: | --- | --- | --- | --- |\n");
    for (idx, h) in ranked_hyps.iter().take(20).enumerate() {
        md.push_str(&format!(
            "| {} | `{}` | {} | `{}` | `{}:{}` | `{}:{}` | `{}` |\n",
            idx + 1,
            h.hypothesis_id,
            h.priority_score,
            h.evidence_class,
            h.fail_lab,
            h.fail_mode,
            h.mech_lab,
            h.mechanism,
            h.evidence_ref
        ));
    }
    md.push('\n');
    md
}

/// Emit reviewable Cairn change proposals under `.cairn/changes/` for the top distinct cross-lab hypotheses.
pub fn emit_cairn_proposals(
    changes_dir: &Path,
    ranked_hyps: &[RankedHypothesis],
    extracted_hybrids: &[ExtractedHybrid],
    max_proposals: usize,
) -> Result<Vec<String>, String> {
    fs::create_dir_all(changes_dir)
        .map_err(|e| format!("failed creating Cairn changes dir: {e}"))?;

    // Pick top distinct capability tags so proposals cover diverse high-leverage bridges.
    let mut selected: Vec<&RankedHypothesis> = Vec::new();
    let mut seen_caps = std::collections::BTreeSet::new();
    for h in ranked_hyps {
        if selected.len() >= max_proposals {
            break;
        }
        if seen_caps.insert(h.capability_tag.clone()) {
            selected.push(h);
        }
    }

    let mut created = Vec::new();
    for h in selected {
        let change_name = format!(
            "hyp-{}-{}",
            sanitize_slug(&h.capability_tag),
            sanitize_slug(&h.mech_lab)
        );
        let dir = changes_dir.join(&change_name);
        fs::create_dir_all(&dir)
            .map_err(|e| format!("failed creating Cairn change `{change_name}`: {e}"))?;

        let cap_key = format!("cap:{}", h.capability_tag);
        let arch_line = extracted_hybrids
            .iter()
            .find(|a| a.supporting_facts.contains(&cap_key))
            .map(|a| {
                format!(
                    "`{}` (Egglog cost `{}` -> `{}`, saving `-{}`)",
                    a.extracted_sexpr, a.initial_cost, a.extracted_cost, a.cost_saving
                )
            })
            .unwrap_or_else(|| "none directly fused".to_string());

        let proposal = format!(
            "# Why\n\n\
             Autonomous cross-vault reconciliation (`vault-reconciler-v1`) identified an untested cross-lab failure bridge:\n\n\
             - **Observed failure mode:** `{}` in `{}`\n\
             - **Candidate cross-lab mechanism:** `{}` from `{}` (`evidence_class = {}`)\n\
             - **Provenance reference:** `{}`\n\
             - **Egglog minimal-cost hybrid extraction:** {}\n\n\
             # What Changes\n\n\
             - Specify a default-off, measure-first consumer experiment pairing `{}` with `{}`.\n\
             - Gate adoption strictly on an independent blind lockbox or contract verification harness in `{}` / `{}` with zero regression on existing verified baselines.\n\n\
             # Non-Claim\n\n\
             This Cairn proposal is a generated research hypothesis (`priority_score = {}`). No sibling repository code, production bundle, or campaign ledger has been mutated.\n",
            h.fail_mode,
            h.fail_lab,
            h.mechanism,
            h.mech_lab,
            h.evidence_class,
            h.evidence_ref,
            arch_line,
            h.fail_mode,
            h.mechanism,
            h.fail_lab,
            h.mech_lab,
            h.priority_score
        );

        let design = format!(
            "# Design — `{change_name}`\n\n\
             ## Hypothesis Tuple\n\n\
             - `hypothesis_id`: `{}`\n\
             - `capability_tag`: `{}`\n\
             - `fail_lab`: `{}`\n\
             - `fail_mode`: `{}`\n\
             - `mech_lab`: `{}`\n\
             - `mechanism`: `{}`\n\
             - `evidence_class`: `{}`\n\
             - `evidence_ref`: `{}`\n\n\
             ## Verification Protocol\n\n\
             1. Freeze fixture and pass/fail thresholds before execution (`0.0` existing-campaign `alpha` spent).\n\
             2. Run matched paired baseline (`fail_mode` unmitigated) vs candidate (`mechanism` applied) on a zero-overlap evaluation pool.\n\
             3. Retain compact aggregate-only evidence with zero host-local paths and explicit negative controls.\n",
            h.hypothesis_id,
            h.capability_tag,
            h.fail_lab,
            h.fail_mode,
            h.mech_lab,
            h.mechanism,
            h.evidence_class,
            h.evidence_ref
        );

        let tasks = format!(
            "# Tasks — `{change_name}`\n\n\
             - [ ] Review provenance reference `{}` and confirm consumer ownership in `{}`.\n\
             - [ ] Freeze bounded default-off evaluation fixture pairing `{}` with `{}`.\n\
             - [ ] Execute paired comparison with exact statistical gate and zero-overlap verification.\n\
             - [ ] Archive aggregate-only verdict receipt and update Mneme vault notes.\n",
            h.evidence_ref, h.fail_lab, h.fail_mode, h.mechanism
        );

        assert_no_host_paths(&proposal, "cairn proposal.md")?;
        assert_no_host_paths(&design, "cairn design.md")?;
        assert_no_host_paths(&tasks, "cairn tasks.md")?;

        fs::write(dir.join("proposal.md"), proposal.as_bytes())
            .map_err(|e| format!("failed writing proposal.md: {e}"))?;
        fs::write(dir.join("design.md"), design.as_bytes())
            .map_err(|e| format!("failed writing design.md: {e}"))?;
        fs::write(dir.join("tasks.md"), tasks.as_bytes())
            .map_err(|e| format!("failed writing tasks.md: {e}"))?;

        created.push(change_name);
    }

    Ok(created)
}

fn sanitize_slug(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}
