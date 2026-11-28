//! Live `mneme` CLI Backend Bridge (`mneme-core` / `mneme-memory` / `mneme-datalog`).
//!
//! Invokes the real `mneme` CLI read-only against a caller-supplied `--mneme-vault <DIR>`
//! (never hardcoded!) to query native Mneme workspace status, committed record snapshots,
//! accepted/disputed/hypothetical beliefs, detected conflicts, root-source corroboration,
//! and revision-bound document extraction candidates.
//!
//! When `--offline` is set (or no vault / binary is available), degrades cleanly to
//! deterministic offline committed-vault ingestion so all tests run hermetically.

use crate::datalog::Database;
use crate::json::{parse_json, JsonValue};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Provenance tag for facts/beliefs/conflicts/corroborations sourced directly from live `mneme`.
pub const PROVENANCE_MNEME_NATIVE: &str = "mneme_native_cli";
/// Provenance tag for multi-repo facts & bridges derived by `research-lab`'s cross-repo Datalog layer.
pub const PROVENANCE_CROSS_REPO_DATALOG: &str = "research_lab_cross_repo_datalog";
/// Provenance tag for architectural rewrites & hybrids derived by `research-lab`'s Egglog e-graph.
pub const PROVENANCE_EGGLOG_EGRAPH: &str = "research_lab_egglog_egraph";

/// Default deterministic evaluation timestamp used when `--mneme-at` is not supplied,
/// keeping repeated reconciliation runs bit-for-bit identical.
pub const DEFAULT_MNEME_AT: &str = "2026-11-28T23:59:59Z";
/// Default Mneme scope queried when the snapshot does not declare scopes and `--mneme-scope` is unset.
pub const DEFAULT_MNEME_SCOPE: &str = "project:rsi-lab";

const MAX_CORROBORATION_QUERIES: usize = 64;
const MAX_DOCUMENT_EXTRACT_QUERIES: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnemeBelief {
    pub record_id: String,
    pub revision_id: String,
    pub subject: String,
    pub predicate: String,
    pub value_summary: String,
    pub stance: String,
    pub lifecycle: String,
    pub origin: String,
    pub asserted_by: String,
    pub scope: String,
    pub superseded_by: Option<String>,
    pub evidence_count: usize,
    pub provenance_engine: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnemeConflict {
    pub scope: String,
    pub subject: String,
    pub predicate: String,
    pub assertion_ids: Vec<String>,
    pub stances: Vec<String>,
    pub assertions: Vec<MnemeBelief>,
    pub provenance_engine: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnemeCorroboration {
    pub assertion_id: String,
    pub revision: Option<String>,
    pub independent_supports: i64,
    pub shared_ancestry: bool,
    pub root_count: usize,
    pub provenance_engine: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnemeDocumentExtract {
    pub record_id: String,
    pub origin_path: String,
    pub source_id: Option<String>,
    pub revision_id: Option<String>,
    pub candidate_count: usize,
    pub provenance_engine: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MnemeBridgeReport {
    pub mode: String,
    pub live_cli_active: bool,
    pub provenance_engine: String,
    pub revision: Option<String>,
    pub manifest_digest: Option<String>,
    pub record_count: Option<i64>,
    pub blob_count: Option<i64>,
    pub sequence: Option<i64>,
    pub eligibility_generation: Option<i64>,
    pub pending_publications: Option<i64>,
    pub working_doc_count: usize,
    pub queried_scopes: Vec<String>,
    pub queried_at: Option<String>,
    pub commands_invoked: Vec<String>,
    pub record_kind_counts: BTreeMap<String, usize>,
    pub snapshot_records: Vec<(String, String, String)>,
    pub beliefs: Vec<MnemeBelief>,
    pub conflicts: Vec<MnemeConflict>,
    pub corroborations: Vec<MnemeCorroboration>,
    pub document_extracts: Vec<MnemeDocumentExtract>,
    pub total_extraction_candidates: usize,
}

impl MnemeBridgeReport {
    pub fn offline(mode: &str, working_doc_count: usize) -> Self {
        Self {
            mode: mode.to_string(),
            live_cli_active: false,
            provenance_engine: PROVENANCE_CROSS_REPO_DATALOG.to_string(),
            revision: None,
            manifest_digest: None,
            record_count: None,
            blob_count: None,
            sequence: None,
            eligibility_generation: None,
            pending_publications: None,
            working_doc_count,
            queried_scopes: Vec::new(),
            queried_at: None,
            commands_invoked: Vec::new(),
            record_kind_counts: BTreeMap::new(),
            snapshot_records: Vec::new(),
            beliefs: Vec::new(),
            conflicts: Vec::new(),
            corroborations: Vec::new(),
            document_extracts: Vec::new(),
            total_extraction_candidates: 0,
        }
    }
}

/// Real `mneme` CLI subprocess bridge (`mneme-core` / `mneme-memory` / `mneme-datalog`).
#[derive(Debug, Clone)]
pub struct MnemeCliBridge {
    binary: PathBuf,
}

impl Default for MnemeCliBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl MnemeCliBridge {
    pub fn new() -> Self {
        Self {
            binary: PathBuf::from("mneme"),
        }
    }

    pub fn with_binary(binary: impl Into<PathBuf>) -> Self {
        Self {
            binary: binary.into(),
        }
    }

    fn run_json(&self, args: &[&str], vault_dir: &Path) -> Option<JsonValue> {
        let out = Command::new(&self.binary)
            .args(args)
            .arg(vault_dir)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        parse_json(&stdout).ok()
    }

    fn run_json_tail(
        &self,
        prefix_args: &[&str],
        vault_dir: &Path,
        tail: &str,
    ) -> Option<JsonValue> {
        let out = Command::new(&self.binary)
            .args(prefix_args)
            .arg(vault_dir)
            .arg(tail)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        parse_json(&stdout).ok()
    }

    /// Query a live read-only Mneme vault using the real `mneme` CLI.
    ///
    /// Executes:
    /// 1. `mneme workspace status <DIR>`
    /// 2. `mneme workspace snapshot <DIR>`
    /// 3. `mneme memory beliefs --scope <S> --at <T> --include-hypothetical --include-disputed <DIR>`
    /// 4. `mneme memory conflicts --scope <S> --at <T> <DIR>`
    /// 5. `mneme memory corroboration <DIR> <ASSERTION_ID>` (for each discovered belief/conflict assertion)
    /// 6. `mneme document extract <DIR> <DOCUMENT_ID>` (for committed document records)
    pub fn query_vault(
        &self,
        vault_dir: &Path,
        scope_override: Option<&str>,
        at_override: Option<&str>,
    ) -> MnemeBridgeReport {
        if !vault_dir.is_dir() {
            return MnemeBridgeReport::offline("offline_committed_vault", 0);
        }

        let working_doc_count = count_files_with_ext(&vault_dir.join("working"), "adoc");

        // 1. `mneme workspace status <DIR>`
        let Some(status_json) = self.run_json(&["workspace", "status"], vault_dir) else {
            return MnemeBridgeReport::offline("offline_working_tree_fallback", working_doc_count);
        };

        let mut commands_invoked = vec!["mneme workspace status".to_string()];
        let revision = status_json
            .get("revision")
            .and_then(JsonValue::as_str)
            .map(ToString::to_string);
        let record_count = status_json.get("recordCount").and_then(JsonValue::as_i64);
        let blob_count = status_json.get("blobCount").and_then(JsonValue::as_i64);
        let sequence = status_json.get("sequence").and_then(JsonValue::as_i64);
        let eligibility_generation = status_json
            .get("eligibilityGeneration")
            .and_then(JsonValue::as_i64);
        let pending_publications = status_json
            .get("pendingPublications")
            .and_then(JsonValue::as_i64);

        // 2. `mneme workspace snapshot <DIR>`
        let mut manifest_digest = None;
        let mut record_kind_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut snapshot_records: Vec<(String, String, String)> = Vec::new();
        let mut discovered_scopes: BTreeSet<String> = BTreeSet::new();
        let mut document_ids: BTreeSet<String> = BTreeSet::new();

        if let Some(snap_json) = self.run_json(&["workspace", "snapshot"], vault_dir) {
            commands_invoked.push("mneme workspace snapshot".to_string());
            manifest_digest = snap_json
                .get("manifestDigest")
                .and_then(JsonValue::as_str)
                .map(ToString::to_string);
            if let Some(records) = snap_json.get("records").and_then(JsonValue::as_array) {
                for rec in records {
                    if let (Some(rid), Some(kind), Some(scope)) = (
                        rec.get("recordId").and_then(JsonValue::as_str),
                        rec.get("kind").and_then(JsonValue::as_str),
                        rec.get("scope").and_then(JsonValue::as_str),
                    ) {
                        *record_kind_counts.entry(kind.to_string()).or_insert(0) += 1;
                        snapshot_records.push((
                            rid.to_string(),
                            kind.to_string(),
                            scope.to_string(),
                        ));
                        discovered_scopes.insert(scope.to_string());
                        if kind == "document" {
                            document_ids.insert(rid.to_string());
                        }
                    }
                }
            }
        }
        snapshot_records.sort();

        // Determine scopes & deterministic `--at` timestamp for belief/conflict queries.
        let queried_scopes: Vec<String> = if let Some(scope) = scope_override {
            vec![scope.to_string()]
        } else if !discovered_scopes.is_empty() {
            discovered_scopes.into_iter().collect()
        } else {
            vec![DEFAULT_MNEME_SCOPE.to_string()]
        };
        let at_ts = at_override.unwrap_or(DEFAULT_MNEME_AT).to_string();

        // 3 & 4. `mneme memory beliefs` and `mneme memory conflicts` per scope
        let mut beliefs: Vec<MnemeBelief> = Vec::new();
        let mut conflicts: Vec<MnemeConflict> = Vec::new();
        let mut assertion_ids_for_corrob: BTreeSet<String> = BTreeSet::new();
        let mut queried_beliefs_once = false;
        let mut queried_conflicts_once = false;

        for scope in &queried_scopes {
            if let Some(beliefs_json) = self.run_json(
                &[
                    "memory",
                    "beliefs",
                    "--scope",
                    scope,
                    "--at",
                    &at_ts,
                    "--include-hypothetical",
                    "--include-disputed",
                ],
                vault_dir,
            ) {
                if !queried_beliefs_once {
                    commands_invoked.push("mneme memory beliefs".to_string());
                    queried_beliefs_once = true;
                }
                let parsed = parse_beliefs_payload(&beliefs_json);
                for b in parsed {
                    assertion_ids_for_corrob.insert(b.record_id.clone());
                    beliefs.push(b);
                }
            }

            if let Some(conflicts_json) = self.run_json(
                &["memory", "conflicts", "--scope", scope, "--at", &at_ts],
                vault_dir,
            ) {
                if !queried_conflicts_once {
                    commands_invoked.push("mneme memory conflicts".to_string());
                    queried_conflicts_once = true;
                }
                let parsed = parse_conflicts_payload(&conflicts_json, scope);
                for c in parsed {
                    for aid in &c.assertion_ids {
                        assertion_ids_for_corrob.insert(aid.clone());
                    }
                    conflicts.push(c);
                }
            }
        }

        // 5. `mneme memory corroboration <DIR> <ASSERTION_ID>`
        let mut corroborations: Vec<MnemeCorroboration> = Vec::new();
        let mut queried_corrob_once = false;
        for aid in assertion_ids_for_corrob
            .into_iter()
            .take(MAX_CORROBORATION_QUERIES)
        {
            if let Some(corr_json) =
                self.run_json_tail(&["memory", "corroboration"], vault_dir, &aid)
            {
                if !queried_corrob_once {
                    commands_invoked.push("mneme memory corroboration".to_string());
                    queried_corrob_once = true;
                }
                if let Some(corr) = parse_corroboration_payload(&aid, &corr_json) {
                    corroborations.push(corr);
                }
            }
        }

        // 6. `mneme document extract <DIR> <DOCUMENT_ID>`
        let mut document_extracts: Vec<MnemeDocumentExtract> = Vec::new();
        let mut total_extraction_candidates = 0usize;
        let mut queried_extract_once = false;
        for doc_id in document_ids.into_iter().take(MAX_DOCUMENT_EXTRACT_QUERIES) {
            if let Some(ext_json) = self.run_json_tail(&["document", "extract"], vault_dir, &doc_id)
            {
                if !queried_extract_once {
                    commands_invoked.push("mneme document extract".to_string());
                    queried_extract_once = true;
                }
                if let Some(ext) = parse_document_extract_payload(&doc_id, &ext_json) {
                    total_extraction_candidates += ext.candidate_count;
                    document_extracts.push(ext);
                }
            }
        }

        beliefs.sort_by(|a, b| a.record_id.cmp(&b.record_id));
        conflicts.sort_by(|a, b| {
            a.scope
                .cmp(&b.scope)
                .then_with(|| a.subject.cmp(&b.subject))
                .then_with(|| a.predicate.cmp(&b.predicate))
        });
        corroborations.sort_by(|a, b| a.assertion_id.cmp(&b.assertion_id));
        document_extracts.sort_by(|a, b| {
            a.origin_path
                .cmp(&b.origin_path)
                .then_with(|| a.record_id.cmp(&b.record_id))
        });

        MnemeBridgeReport {
            mode: "live_mneme_cli_bridge".to_string(),
            live_cli_active: true,
            provenance_engine: PROVENANCE_MNEME_NATIVE.to_string(),
            revision,
            manifest_digest,
            record_count,
            blob_count,
            sequence,
            eligibility_generation,
            pending_publications,
            working_doc_count,
            queried_scopes,
            queried_at: Some(at_ts),
            commands_invoked,
            record_kind_counts,
            snapshot_records,
            beliefs,
            conflicts,
            corroborations,
            document_extracts,
            total_extraction_candidates,
        }
    }

    /// Parse a pre-captured `mneme workspace snapshot` JSON file (offline portability).
    pub fn parse_precaptured_snapshot(snap_path: &Path) -> Option<MnemeBridgeReport> {
        let raw = fs::read_to_string(snap_path).ok()?;
        let val = parse_json(&raw).ok()?;
        let manifest_digest = val
            .get("manifestDigest")
            .and_then(JsonValue::as_str)
            .map(ToString::to_string);
        let revision = val
            .get("revision")
            .and_then(JsonValue::as_str)
            .or_else(|| val.get("parent").and_then(JsonValue::as_str))
            .map(ToString::to_string);
        let record_count = val
            .get("records")
            .and_then(JsonValue::as_array)
            .map(|a| a.len() as i64)
            .or_else(|| val.get("recordCount").and_then(JsonValue::as_i64));
        let blob_count = val.get("blobCount").and_then(JsonValue::as_i64);
        let sequence = val.get("sequence").and_then(JsonValue::as_i64);
        let eligibility_generation = val.get("eligibilityGeneration").and_then(JsonValue::as_i64);

        let mut record_kind_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut snapshot_records = Vec::new();
        let mut scopes = BTreeSet::new();
        if let Some(records) = val.get("records").and_then(JsonValue::as_array) {
            for rec in records {
                if let (Some(rid), Some(kind), Some(scope)) = (
                    rec.get("recordId").and_then(JsonValue::as_str),
                    rec.get("kind").and_then(JsonValue::as_str),
                    rec.get("scope").and_then(JsonValue::as_str),
                ) {
                    *record_kind_counts.entry(kind.to_string()).or_insert(0) += 1;
                    snapshot_records.push((rid.to_string(), kind.to_string(), scope.to_string()));
                    scopes.insert(scope.to_string());
                }
            }
        }
        snapshot_records.sort();

        Some(MnemeBridgeReport {
            mode: "precaptured_mneme_snapshot".to_string(),
            live_cli_active: false,
            provenance_engine: PROVENANCE_MNEME_NATIVE.to_string(),
            revision,
            manifest_digest,
            record_count,
            blob_count,
            sequence,
            eligibility_generation,
            pending_publications: Some(0),
            working_doc_count: 0,
            queried_scopes: scopes.into_iter().collect(),
            queried_at: None,
            commands_invoked: vec!["precaptured:mneme workspace snapshot".to_string()],
            record_kind_counts,
            snapshot_records,
            beliefs: Vec::new(),
            conflicts: Vec::new(),
            corroborations: Vec::new(),
            document_extracts: Vec::new(),
            total_extraction_candidates: 0,
        })
    }
}

/// Project live Mneme CLI records, beliefs, conflicts, corroborations, and document extracts
/// into the reconciliation Datalog EDB with explicit `mneme_native_cli` provenance.
pub fn ingest_bridge_into_datalog(report: &MnemeBridgeReport, db: &mut Database) {
    for (rid, kind, scope) in &report.snapshot_records {
        db.insert_strs("mneme_record", &[rid, kind, scope]);
    }

    for ext in &report.document_extracts {
        let count_str = ext.candidate_count.to_string();
        db.insert_strs(
            "mneme_document_extract",
            &[
                &ext.record_id,
                &ext.origin_path,
                &count_str,
                &ext.provenance_engine,
            ],
        );
    }

    for b in &report.beliefs {
        db.insert_strs(
            "mneme_belief",
            &[
                &b.record_id,
                &b.scope,
                &b.subject,
                &b.predicate,
                &b.stance,
                &b.lifecycle,
                &b.provenance_engine,
            ],
        );

        let claim_id = format!("mneme_assertion_{}", short_id(&b.record_id));
        let topic = format!("{}::{}", short_id(&b.subject), b.predicate);
        let polarity = match b.stance.as_str() {
            "affirm" => "positive",
            "deny" => "negative",
            _ => "hypothesis",
        };
        let verdict = format!("MNEME_{}:{}", b.lifecycle.to_uppercase(), b.value_summary);
        let evidence_ref = format!("mneme://{}/assertion/{}", b.scope, b.record_id);
        db.insert_strs(
            "claim",
            &[
                &claim_id,
                "mneme",
                &topic,
                &verdict,
                polarity,
                &evidence_ref,
            ],
        );
        db.insert_strs("claim_provenance", &[&claim_id, &b.provenance_engine]);

        if let Some(sup_id) = &b.superseded_by {
            let new_claim_id = format!("mneme_assertion_{}", short_id(sup_id));
            db.insert_strs("superseded_by", &[&claim_id, &new_claim_id]);
        }
    }

    for c in &report.conflicts {
        if c.assertion_ids.len() >= 2 {
            for i in 0..c.assertion_ids.len() {
                for j in (i + 1)..c.assertion_ids.len() {
                    db.insert_strs(
                        "mneme_conflict",
                        &[
                            &c.scope,
                            &c.subject,
                            &c.predicate,
                            &c.assertion_ids[i],
                            &c.assertion_ids[j],
                            &c.provenance_engine,
                        ],
                    );
                }
            }
        } else if let Some(first) = c.assertion_ids.first() {
            db.insert_strs(
                "mneme_conflict",
                &[
                    &c.scope,
                    &c.subject,
                    &c.predicate,
                    first,
                    first,
                    &c.provenance_engine,
                ],
            );
        }
    }

    for cor in &report.corroborations {
        let ind = cor.independent_supports.to_string();
        let shared = if cor.shared_ancestry { "true" } else { "false" };
        let roots = cor.root_count.to_string();
        db.insert_strs(
            "mneme_corroboration",
            &[
                &cor.assertion_id,
                &ind,
                shared,
                &roots,
                &cor.provenance_engine,
            ],
        );
    }
}

pub fn parse_beliefs_payload(val: &JsonValue) -> Vec<MnemeBelief> {
    let Some(arr) = val.get("beliefs").and_then(JsonValue::as_array) else {
        return Vec::new();
    };
    arr.iter().filter_map(parse_assertion_view).collect()
}

pub fn parse_conflicts_payload(val: &JsonValue, fallback_scope: &str) -> Vec<MnemeConflict> {
    let scope = val
        .get("scope")
        .and_then(JsonValue::as_str)
        .unwrap_or(fallback_scope);
    let Some(arr) = val.get("conflicts").and_then(JsonValue::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let Some(subject) = item.get("subject").and_then(JsonValue::as_str) else {
            continue;
        };
        let Some(predicate) = item.get("predicate").and_then(JsonValue::as_str) else {
            continue;
        };
        let assertions: Vec<MnemeBelief> = item
            .get("assertions")
            .and_then(JsonValue::as_array)
            .map(|a| a.iter().filter_map(parse_assertion_view).collect())
            .unwrap_or_default();
        let assertion_ids: Vec<String> = assertions.iter().map(|a| a.record_id.clone()).collect();
        let stances: Vec<String> = assertions.iter().map(|a| a.stance.clone()).collect();
        out.push(MnemeConflict {
            scope: scope.to_string(),
            subject: subject.to_string(),
            predicate: predicate.to_string(),
            assertion_ids,
            stances,
            assertions,
            provenance_engine: PROVENANCE_MNEME_NATIVE.to_string(),
        });
    }
    out
}

pub fn parse_corroboration_payload(
    assertion_id: &str,
    val: &JsonValue,
) -> Option<MnemeCorroboration> {
    let independent_supports = val.get("independentSupports").and_then(JsonValue::as_i64)?;
    let shared_ancestry = val
        .get("sharedAncestry")
        .and_then(JsonValue::as_bool)
        .unwrap_or(false);
    let root_count = val
        .get("roots")
        .and_then(JsonValue::as_array)
        .map_or(0, <[JsonValue]>::len);
    let revision = val
        .get("revision")
        .and_then(JsonValue::as_str)
        .map(ToString::to_string);
    Some(MnemeCorroboration {
        assertion_id: assertion_id.to_string(),
        revision,
        independent_supports,
        shared_ancestry,
        root_count,
        provenance_engine: PROVENANCE_MNEME_NATIVE.to_string(),
    })
}

pub fn parse_document_extract_payload(
    doc_id: &str,
    val: &JsonValue,
) -> Option<MnemeDocumentExtract> {
    let cands = val.get("candidates").and_then(JsonValue::as_array)?;
    let first = cands.first();
    let raw_origin = first
        .and_then(|c| c.get("originPath"))
        .and_then(JsonValue::as_str)
        .unwrap_or("unknown");
    let origin_path = sanitize_relative_path(raw_origin);
    let source_id = first
        .and_then(|c| c.get("source"))
        .and_then(JsonValue::as_str)
        .map(ToString::to_string);
    let revision_id = first
        .and_then(|c| c.get("revision"))
        .and_then(JsonValue::as_str)
        .map(ToString::to_string);
    Some(MnemeDocumentExtract {
        record_id: doc_id.to_string(),
        origin_path,
        source_id,
        revision_id,
        candidate_count: cands.len(),
        provenance_engine: PROVENANCE_MNEME_NATIVE.to_string(),
    })
}

fn parse_assertion_view(item: &JsonValue) -> Option<MnemeBelief> {
    let record_id = item.get("recordId").and_then(JsonValue::as_str)?;
    let revision_id = item
        .get("revisionId")
        .and_then(JsonValue::as_str)
        .unwrap_or("");
    let subject = item.get("subject").and_then(JsonValue::as_str)?;
    let predicate = item.get("predicate").and_then(JsonValue::as_str)?;
    let stance = item
        .get("stance")
        .and_then(JsonValue::as_str)
        .unwrap_or("affirm");
    let lifecycle = item
        .get("lifecycle")
        .and_then(JsonValue::as_str)
        .unwrap_or("accepted");
    let origin = item
        .get("origin")
        .and_then(JsonValue::as_str)
        .unwrap_or("direct");
    let asserted_by = item
        .get("assertedBy")
        .and_then(JsonValue::as_str)
        .unwrap_or("unknown");
    let scope = item
        .get("scope")
        .and_then(JsonValue::as_str)
        .unwrap_or(DEFAULT_MNEME_SCOPE);
    let superseded_by = item
        .get("supersededBy")
        .and_then(JsonValue::as_str)
        .map(ToString::to_string);
    let evidence_count = item
        .get("evidence")
        .and_then(JsonValue::as_array)
        .map_or(0, <[JsonValue]>::len);
    let value_summary = item
        .get("value")
        .map(summarize_mneme_value)
        .unwrap_or_else(|| "null".to_string());

    Some(MnemeBelief {
        record_id: record_id.to_string(),
        revision_id: revision_id.to_string(),
        subject: subject.to_string(),
        predicate: predicate.to_string(),
        value_summary,
        stance: stance.to_string(),
        lifecycle: lifecycle.to_string(),
        origin: origin.to_string(),
        asserted_by: asserted_by.to_string(),
        scope: scope.to_string(),
        superseded_by,
        evidence_count,
        provenance_engine: PROVENANCE_MNEME_NATIVE.to_string(),
    })
}

fn summarize_mneme_value(val: &JsonValue) -> String {
    match val {
        JsonValue::Null => "null".to_string(),
        JsonValue::Bool(b) => b.to_string(),
        JsonValue::Int(i) => i.to_string(),
        JsonValue::Float(f) => format!("{f}"),
        JsonValue::Str(s) => sanitize_relative_path(s).chars().take(80).collect(),
        JsonValue::Object(m) => {
            if let Some(s) = m.get("value").and_then(JsonValue::as_str) {
                sanitize_relative_path(s).chars().take(80).collect()
            } else if let Some(s) = m.get("string").and_then(JsonValue::as_str) {
                sanitize_relative_path(s).chars().take(80).collect()
            } else {
                format!("object({} keys)", m.len())
            }
        }
        JsonValue::Array(a) => format!("array({} items)", a.len()),
    }
}

fn sanitize_relative_path(s: &str) -> String {
    for forbidden in ["/home/", "/Users/", "/root/", "/nix/store/"] {
        if s.contains(forbidden) {
            return Path::new(s)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("redacted-path")
                .to_string();
        }
    }
    s.to_string()
}

fn short_id(id: &str) -> &str {
    if id.len() > 12 {
        &id[..12]
    } else {
        id
    }
}

fn count_files_with_ext(dir: &Path, ext: &str) -> usize {
    if !dir.is_dir() {
        return 0;
    }
    let mut count = 0usize;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(cur) = stack.pop() {
        if let Ok(entries) = fs::read_dir(cur) {
            for entry in entries.filter_map(Result::ok) {
                let p = entry.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().and_then(|e| e.to_str()) == Some(ext) {
                    count += 1;
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parses_real_mneme_beliefs_conflicts_and_corroboration_json() {
        let beliefs_json = parse_json(
            r#"{
              "revision": "5690aa51025c80e5b780a40c7cdf053e",
              "scope": "project:rsi-lab",
              "at": "2026-11-28T23:59:59Z",
              "beliefs": [
                {
                  "recordId": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                  "revisionId": "11111111111111111111111111111111",
                  "subject": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                  "predicate": "wave.z3.verdict",
                  "value": "compact-discrete-preferred",
                  "stance": "affirm",
                  "lifecycle": "accepted",
                  "origin": "direct",
                  "assertedBy": "operator",
                  "scope": "project:rsi-lab",
                  "validTime": {"kind": "unknown"},
                  "decision": null,
                  "evidence": ["cccccccccccccccccccccccccccccccc"],
                  "supersededBy": null
                }
              ]
            }"#,
        )
        .expect("beliefs json");

        let beliefs = parse_beliefs_payload(&beliefs_json);
        assert_eq!(beliefs.len(), 1);
        assert_eq!(beliefs[0].predicate, "wave.z3.verdict");
        assert_eq!(beliefs[0].stance, "affirm");
        assert_eq!(beliefs[0].provenance_engine, PROVENANCE_MNEME_NATIVE);

        let conflicts_json = parse_json(
            r#"{
              "revision": "5690aa51025c80e5b780a40c7cdf053e",
              "scope": "project:rsi-lab",
              "at": "2026-11-28T23:59:59Z",
              "conflicts": [
                {
                  "subject": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                  "predicate": "latent_bridge.beats_text",
                  "assertions": [
                    {
                      "recordId": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                      "revisionId": "1111",
                      "subject": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                      "predicate": "latent_bridge.beats_text",
                      "value": "yes",
                      "stance": "affirm",
                      "lifecycle": "disputed",
                      "origin": "direct",
                      "assertedBy": "hyp",
                      "scope": "project:rsi-lab",
                      "evidence": []
                    },
                    {
                      "recordId": "dddddddddddddddddddddddddddddddd",
                      "revisionId": "2222",
                      "subject": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                      "predicate": "latent_bridge.beats_text",
                      "value": "no",
                      "stance": "deny",
                      "lifecycle": "disputed",
                      "origin": "direct",
                      "assertedBy": "wave-z3",
                      "scope": "project:rsi-lab",
                      "evidence": []
                    }
                  ]
                }
              ]
            }"#,
        )
        .expect("conflicts json");

        let conflicts = parse_conflicts_payload(&conflicts_json, "project:rsi-lab");
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].assertion_ids.len(), 2);
        assert_eq!(conflicts[0].provenance_engine, PROVENANCE_MNEME_NATIVE);

        let corr_json = parse_json(
            r#"{
              "revision": "5690aa51025c80e5b780a40c7cdf053e",
              "independentSupports": 2,
              "sharedAncestry": false,
              "roots": [
                {"source": "s1", "revision": "r1"},
                {"source": "s2", "revision": "r2"}
              ]
            }"#,
        )
        .expect("corrob json");
        let corr = parse_corroboration_payload("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", &corr_json)
            .expect("corroboration");
        assert_eq!(corr.independent_supports, 2);
        assert!(!corr.shared_ancestry);
        assert_eq!(corr.root_count, 2);

        let mut report = MnemeBridgeReport::offline("live_mneme_cli_bridge", 0);
        report.live_cli_active = true;
        report.beliefs = beliefs;
        report.conflicts = conflicts;
        report.corroborations = vec![corr];
        let mut db = Database::new();
        ingest_bridge_into_datalog(&report, &mut db);

        assert_eq!(db.relation_count("mneme_belief"), 1);
        assert_eq!(db.relation_count("mneme_conflict"), 1);
        assert_eq!(db.relation_count("mneme_corroboration"), 1);
        assert_eq!(db.relation_count("claim"), 1);
        assert_eq!(db.relation_count("claim_provenance"), 1);
    }

    #[cfg(unix)]
    #[test]
    fn mock_mneme_cli_subprocess_roundtrip() {
        use std::os::unix::fs::PermissionsExt;

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp = std::env::temp_dir().join(format!("mneme_bridge_mock_{nanos}"));
        let vault = tmp.join("vault");
        fs::create_dir_all(&vault).unwrap();

        let mock_bin = tmp.join("mock-mneme.sh");
        let script = r#"#!/bin/sh
cmd="$1"
sub="$2"
case "$cmd:$sub" in
  workspace:status)
    echo '{"revision":"rev123","sequence":9,"recordCount":2,"blobCount":4,"eligibilityGeneration":1,"pendingPublications":0}'
    ;;
  workspace:snapshot)
    echo '{"manifestDigest":"dig999","parent":"rev122","eligibilityGeneration":1,"records":[{"recordId":"doc001","revisionId":"drev1","kind":"document","scope":"project:rsi-lab"},{"recordId":"src001","revisionId":"srev1","kind":"source-revision","scope":"project:rsi-lab"}]}'
    ;;
  memory:beliefs)
    echo '{"revision":"rev123","scope":"project:rsi-lab","at":"2026-11-28T23:59:59Z","beliefs":[{"recordId":"asrt0001","revisionId":"arev1","subject":"subj0001","predicate":"grow.birth_drift","value":"0.0","stance":"affirm","lifecycle":"accepted","origin":"direct","assertedBy":"wave-y5","scope":"project:rsi-lab","evidence":["ev1"],"supersededBy":null}]}'
    ;;
  memory:conflicts)
    echo '{"revision":"rev123","scope":"project:rsi-lab","at":"2026-11-28T23:59:59Z","conflicts":[{"subject":"subj0002","predicate":"latent.beats_text","assertions":[{"recordId":"asrt0002","revisionId":"arev2","subject":"subj0002","predicate":"latent.beats_text","value":"true","stance":"affirm","lifecycle":"disputed","origin":"direct","assertedBy":"a","scope":"project:rsi-lab","evidence":[]},{"recordId":"asrt0003","revisionId":"arev3","subject":"subj0002","predicate":"latent.beats_text","value":"false","stance":"deny","lifecycle":"disputed","origin":"direct","assertedBy":"b","scope":"project:rsi-lab","evidence":[]}]}]}'
    ;;
  memory:corroboration)
    echo '{"revision":"rev123","independentSupports":2,"sharedAncestry":false,"roots":[{"source":"src001","revision":"srev1"},{"source":"src002","revision":"srev2"}]}'
    ;;
  document:extract)
    echo '{"candidates":[{"document":"doc001","originPath":"rsi-lab/27-wave-y5.adoc","revision":"drev1","source":"src001","span":{"start":0,"end":10},"text":"ok","occurrences":[]}]}'
    ;;
  *)
    exit 1
    ;;
esac
"#;
        fs::write(&mock_bin, script).unwrap();
        let mut perms = fs::metadata(&mock_bin).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&mock_bin, perms).unwrap();

        let bridge = MnemeCliBridge::with_binary(&mock_bin);
        let report = bridge.query_vault(&vault, None, None);

        assert!(report.live_cli_active);
        assert_eq!(report.mode, "live_mneme_cli_bridge");
        assert_eq!(report.revision.as_deref(), Some("rev123"));
        assert_eq!(report.manifest_digest.as_deref(), Some("dig999"));
        assert_eq!(report.beliefs.len(), 1);
        assert_eq!(report.conflicts.len(), 1);
        assert_eq!(report.corroborations.len(), 3);
        assert_eq!(report.document_extracts.len(), 1);
        assert_eq!(report.total_extraction_candidates, 1);
        assert!(report
            .commands_invoked
            .contains(&"mneme memory beliefs".to_string()));
        assert!(report
            .commands_invoked
            .contains(&"mneme memory conflicts".to_string()));
        assert!(report
            .commands_invoked
            .contains(&"mneme memory corroboration".to_string()));
        assert!(report
            .commands_invoked
            .contains(&"mneme document extract".to_string()));

        let _ = fs::remove_dir_all(&tmp);
    }
}
