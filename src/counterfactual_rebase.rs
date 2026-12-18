//! Counterfactual Retraction Rebase as a Floating-Tip Derivation (`drv-mneme`).
//!
//! Models cross-vault `reconcile` as a purely functional, content-addressed floating-tip
//! derivation over `research-lab`'s canonical `onix_egglog` core (`DatalogEngine` + `EGraph`)
//! and FIPS 180-4 SHA-256 canonical hashing (`crate::sha256`).
//!
//! Given a partitioned base vault state `V_base`, cross-vault reconciliation rules, an Egglog
//! rewrite/probe specification, and a counterfactual retraction event injected at checkpoint `t`
//! producing branch parent `V_retracted`:
//! 1. Computes per-partition canonical digests for `V_base` and `V_retracted` to identify
//!    `early_cutoff_partitions` (unchanged partitions whose digest matches `V_base`) vs
//!    `invalidated_partitions`.
//! 2. Rebases the downstream stratified Datalog + Egglog equality-saturation + hypothesis
//!    discovery derivation chain cleanly onto `V_retracted` (skipping recomputation entirely
//!    when all partitions hit early cutoff).
//! 3. Partitions resulting beliefs deterministically into `active_claims`,
//!    `retracted_transitive`, `novel_hypotheses`, and `early_cutoff_partitions`.
//! 4. Proves zero stale belief leakage from retracted premises into derived claims,
//!    hypotheses, or Egglog equivalence classes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::datalog::build_reconciliation_program;
use crate::onix_egglog::{
    CostModel, DatalogEngine, EgglogSession, EvalStats, Program, RecExpr, RewriteRule, Rule,
    SaturationConfig, SaturationStats, StratificationError,
};
use crate::sha256::sha256_hex;

/// Schema version tag for floating-tip reconciliation derivations.
pub const FLOATING_TIP_RECONCILE_SCHEMA_V1: &str = "research-lab.floating-tip-reconcile.v1";

const PARTITION_FACTS_DOMAIN_V1: &str = "research-lab.vault-partition-facts.v1";
const VAULT_TIP_DOMAIN_V1: &str = "research-lab.vault-tip-state.v1";
const RULES_DOMAIN_V1: &str = "research-lab.reconcile-rules.v1";
const OUTPUT_DOMAIN_V1: &str = "research-lab.reconcile-output.v1";
const DERIVATION_ID_DOMAIN_V1: &str = "research-lab.floating-tip-derivation.v1";

/// A single claim stored inside a vault partition.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct VaultClaim {
    pub claim_id: String,
    pub lab: String,
    pub topic: String,
    pub verdict: String,
    pub polarity: String,
    pub evidence_ref: String,
    pub checkpoint: u64,
}

/// A cross-lab failure mode fact stored inside a vault partition.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct VaultFailureMode {
    pub fail_lab: String,
    pub fail_mode: String,
    pub cap_tag: String,
    pub fail_ref: String,
    pub checkpoint: u64,
}

/// A cross-lab mechanism fact stored inside a vault partition.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct VaultMechanism {
    pub mech_lab: String,
    pub mechanism: String,
    pub cap_tag: String,
    pub evidence_ref: String,
    pub checkpoint: u64,
}

/// A timestamped retraction event recorded inside a vault partition.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct VaultRetractionRecord {
    pub event_id: String,
    pub entity_id: String,
    pub checkpoint: u64,
    pub reason: String,
}

/// A single logical vault partition (e.g., per-lab or per-entity scope) whose canonical
/// fact digest governs early-cutoff cache reuse.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VaultPartition {
    pub partition_id: String,
    pub claims: Vec<VaultClaim>,
    /// `(child_id, parent_id, checkpoint)` -> `depends_on(child_id, parent_id)`.
    pub dependencies: Vec<(String, String, u64)>,
    /// `(old_id, new_id, checkpoint)` -> `superseded_by(old_id, new_id)`.
    pub supersessions: Vec<(String, String, u64)>,
    pub retractions: Vec<VaultRetractionRecord>,
    pub failure_modes: Vec<VaultFailureMode>,
    pub mechanisms: Vec<VaultMechanism>,
    /// `(fail_mode, mechanism, checkpoint)` -> `tested_pair(fail_mode, mechanism)`.
    pub tested_pairs: Vec<(String, String, u64)>,
    /// `(fail_mode, mechanism, checkpoint)` -> `already_proposed(fail_mode, mechanism)`.
    pub already_proposed: Vec<(String, String, u64)>,
    /// Additional EDB facts `(predicate, tuple, checkpoint)` owned by this partition.
    pub extra_facts: Vec<(String, Vec<String>, u64)>,
}

impl VaultPartition {
    pub fn new(partition_id: impl Into<String>) -> Self {
        Self {
            partition_id: partition_id.into(),
            ..Self::default()
        }
    }

    pub fn add_claim(&mut self, claim: VaultClaim) -> &mut Self {
        self.claims.push(claim);
        self
    }

    pub fn add_dependency(
        &mut self,
        child_id: impl Into<String>,
        parent_id: impl Into<String>,
        checkpoint: u64,
    ) -> &mut Self {
        self.dependencies
            .push((child_id.into(), parent_id.into(), checkpoint));
        self
    }

    pub fn add_supersession(
        &mut self,
        old_id: impl Into<String>,
        new_id: impl Into<String>,
        checkpoint: u64,
    ) -> &mut Self {
        self.supersessions
            .push((old_id.into(), new_id.into(), checkpoint));
        self
    }

    pub fn add_retraction(&mut self, retraction: VaultRetractionRecord) -> &mut Self {
        self.retractions.push(retraction);
        self
    }

    pub fn add_failure_mode(&mut self, fm: VaultFailureMode) -> &mut Self {
        self.failure_modes.push(fm);
        self
    }

    pub fn add_mechanism(&mut self, mech: VaultMechanism) -> &mut Self {
        self.mechanisms.push(mech);
        self
    }

    pub fn add_tested_pair(
        &mut self,
        fail_mode: impl Into<String>,
        mechanism: impl Into<String>,
        checkpoint: u64,
    ) -> &mut Self {
        self.tested_pairs
            .push((fail_mode.into(), mechanism.into(), checkpoint));
        self
    }

    pub fn add_already_proposed(
        &mut self,
        fail_mode: impl Into<String>,
        mechanism: impl Into<String>,
        checkpoint: u64,
    ) -> &mut Self {
        self.already_proposed
            .push((fail_mode.into(), mechanism.into(), checkpoint));
        self
    }

    pub fn add_extra_fact(
        &mut self,
        pred: impl Into<String>,
        tuple: Vec<String>,
        checkpoint: u64,
    ) -> &mut Self {
        self.extra_facts.push((pred.into(), tuple, checkpoint));
        self
    }

    /// True if this partition defines a claim, failure mode, or mechanism with `entity_id`.
    pub fn owns_entity(&self, entity_id: &str) -> bool {
        self.claims.iter().any(|c| c.claim_id == entity_id)
            || self.failure_modes.iter().any(|f| f.fail_mode == entity_id)
            || self.mechanisms.iter().any(|m| m.mechanism == entity_id)
    }

    /// Materialize the canonical, sorted EDB fact multiset active at `<= checkpoint`.
    fn canonical_facts_at(&self, checkpoint: u64) -> BTreeMap<String, BTreeSet<Vec<String>>> {
        let mut facts: BTreeMap<String, BTreeSet<Vec<String>>> = BTreeMap::new();
        let mut push = |pred: &str, tuple: Vec<String>| {
            facts.entry(pred.to_string()).or_default().insert(tuple);
        };

        for c in &self.claims {
            if c.checkpoint <= checkpoint {
                push(
                    "claim",
                    vec![
                        c.claim_id.clone(),
                        c.lab.clone(),
                        c.topic.clone(),
                        c.verdict.clone(),
                        c.polarity.clone(),
                        c.evidence_ref.clone(),
                    ],
                );
            }
        }
        for (child, parent, cp) in &self.dependencies {
            if *cp <= checkpoint {
                push("depends_on", vec![child.clone(), parent.clone()]);
            }
        }
        for (old_id, new_id, cp) in &self.supersessions {
            if *cp <= checkpoint {
                push("superseded_by", vec![old_id.clone(), new_id.clone()]);
            }
        }
        for r in &self.retractions {
            if r.checkpoint <= checkpoint {
                push("retracted", vec![r.entity_id.clone()]);
            }
        }
        for fm in &self.failure_modes {
            if fm.checkpoint <= checkpoint {
                push(
                    "failure_mode",
                    vec![
                        fm.fail_lab.clone(),
                        fm.fail_mode.clone(),
                        fm.cap_tag.clone(),
                        fm.fail_ref.clone(),
                    ],
                );
            }
        }
        for m in &self.mechanisms {
            if m.checkpoint <= checkpoint {
                push(
                    "mechanism",
                    vec![
                        m.mech_lab.clone(),
                        m.mechanism.clone(),
                        m.cap_tag.clone(),
                        m.evidence_ref.clone(),
                    ],
                );
            }
        }
        for (fm, mech, cp) in &self.tested_pairs {
            if *cp <= checkpoint {
                push("tested_pair", vec![fm.clone(), mech.clone()]);
            }
        }
        for (fm, mech, cp) in &self.already_proposed {
            if *cp <= checkpoint {
                push("already_proposed", vec![fm.clone(), mech.clone()]);
            }
        }
        for (pred, tuple, cp) in &self.extra_facts {
            if *cp <= checkpoint {
                push(pred, tuple.clone());
            }
        }
        facts
    }

    /// Compute the deterministic canonical SHA-256 digest of this partition at `<= checkpoint`.
    pub fn canonical_digest_at(&self, checkpoint: u64) -> String {
        let facts = self.canonical_facts_at(checkpoint);
        hash_partition_facts(&self.partition_id, &facts)
    }
}

/// Partitioned immutable vault state serving as the parent input (`V_base` or `V_retracted`)
/// to a floating-tip reconciliation derivation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VaultState {
    pub partitions: BTreeMap<String, VaultPartition>,
}

impl VaultState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_partition(&mut self, partition: VaultPartition) -> &mut Self {
        self.partitions
            .insert(partition.partition_id.clone(), partition);
        self
    }

    pub fn partition_mut(&mut self, partition_id: &str) -> &mut VaultPartition {
        self.partitions
            .entry(partition_id.to_string())
            .or_insert_with(|| VaultPartition::new(partition_id))
    }

    /// Compute per-partition canonical digests at `<= checkpoint`.
    pub fn partition_digests_at(&self, checkpoint: u64) -> BTreeMap<String, String> {
        self.partitions
            .iter()
            .map(|(pid, part)| (pid.clone(), part.canonical_digest_at(checkpoint)))
            .collect()
    }

    /// Compute the canonical vault tip digest at `<= checkpoint`.
    pub fn canonical_tip_digest_at(&self, checkpoint: u64) -> String {
        let part_digests = self.partition_digests_at(checkpoint);
        hash_vault_tip(&part_digests)
    }

    /// Construct branch parent `V_retracted` by injecting a counterfactual retraction event
    /// without mutating `self`.
    pub fn with_counterfactual_retraction(
        &self,
        event: &CounterfactualRetractionEvent,
    ) -> Result<(Self, String), CounterfactualRebaseError> {
        if event.event_id.is_empty() {
            return Err(CounterfactualRebaseError::EmptyField("event_id"));
        }
        if event.target_entity_id.is_empty() {
            return Err(CounterfactualRebaseError::EmptyField("target_entity_id"));
        }

        let target_partition = match &event.partition_id {
            Some(pid) if !pid.is_empty() => pid.clone(),
            _ => self
                .partitions
                .iter()
                .find_map(|(pid, part)| {
                    if part.owns_entity(&event.target_entity_id) {
                        Some(pid.clone())
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| "counterfactual".to_string()),
        };

        let mut next = self.clone();
        next.partition_mut(&target_partition)
            .add_retraction(VaultRetractionRecord {
                event_id: event.event_id.clone(),
                entity_id: event.target_entity_id.clone(),
                checkpoint: event.checkpoint,
                reason: event.reason.clone(),
            });
        Ok((next, target_partition))
    }
}

/// A counterfactual retraction event injected at checkpoint `t` to form `V_retracted`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterfactualRetractionEvent {
    pub event_id: String,
    pub target_entity_id: String,
    pub checkpoint: u64,
    /// Optional explicit partition; if `None`, inferred from the partition owning `target_entity_id`.
    pub partition_id: Option<String>,
    pub reason: String,
}

/// Projection from a derived Datalog relation column into Egglog `required_facts` guard tokens.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct GuardProjection {
    pub relation: String,
    pub column_index: usize,
    pub prefix: String,
}

impl GuardProjection {
    pub fn new(
        relation: impl Into<String>,
        column_index: usize,
        prefix: impl Into<String>,
    ) -> Self {
        Self {
            relation: relation.into(),
            column_index,
            prefix: prefix.into(),
        }
    }
}

/// Named Egglog equivalence probe `(probe_id, lhs, rhs)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgglogEquivalenceProbe {
    pub probe_id: String,
    pub lhs: RecExpr,
    pub rhs: RecExpr,
}

/// Egglog specification bundled into a floating-tip reconciliation derivation.
#[derive(Debug, Clone)]
pub struct ReconcileEgglogSpec {
    pub rewrites: Vec<RewriteRule>,
    pub guard_projections: Vec<GuardProjection>,
    pub candidate_exprs: BTreeMap<String, RecExpr>,
    pub equivalence_probes: Vec<EgglogEquivalenceProbe>,
    pub cost_model: CostModel,
    pub saturation_config: SaturationConfig,
}

impl Default for ReconcileEgglogSpec {
    fn default() -> Self {
        Self {
            rewrites: Vec::new(),
            guard_projections: vec![
                GuardProjection::new("active_claim", 0, "claim:"),
                GuardProjection::new("active_claim", 2, "topic:"),
                GuardProjection::new("novel_hypothesis", 4, "cap:"),
            ],
            candidate_exprs: BTreeMap::new(),
            equivalence_probes: Vec::new(),
            cost_model: CostModel::default(),
            saturation_config: SaturationConfig::default(),
        }
    }
}

/// Purely functional, content-addressed floating-tip derivation of `reconcile`
/// over a vault snapshot at checkpoint `tip_checkpoint`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloatingTipReconcileDerivation {
    pub schema_version: String,
    pub tip_checkpoint: u64,
    pub parent_vault_digest: String,
    pub rules_digest: String,
    pub output_digest: String,
    pub derivation_digest: String,
    pub partition_digests: BTreeMap<String, String>,
    pub datalog_stats: EvalStats,
    pub egglog_stats: SaturationStats,
    pub active_claims: BTreeSet<Vec<String>>,
    pub retracted_transitive: BTreeSet<Vec<String>>,
    pub stale_beliefs: BTreeSet<Vec<String>>,
    pub contradiction_pairs: BTreeSet<Vec<String>>,
    pub resolved_supersessions: BTreeSet<Vec<String>>,
    pub failure_bridges: BTreeSet<Vec<String>>,
    pub novel_hypotheses: BTreeSet<Vec<String>>,
    pub active_guard_tokens: BTreeSet<String>,
    pub extracted_exprs: BTreeMap<String, (u64, String)>,
    pub equivalence_results: BTreeMap<String, bool>,
}

impl FloatingTipReconcileDerivation {
    /// Evaluate `reconcile` purely functionally on `vault` at `tip_checkpoint` using
    /// `onix_egglog` (`DatalogEngine` + `EgglogSession` / `EGraph`).
    pub fn evaluate(
        vault: &VaultState,
        tip_checkpoint: u64,
        extra_rules: &[Rule],
        egglog_spec: &ReconcileEgglogSpec,
    ) -> Result<Self, CounterfactualRebaseError> {
        let mut program = build_reconciliation_program();
        for rule in extra_rules {
            program.add_rule(rule.clone());
        }

        let partition_digests = vault.partition_digests_at(tip_checkpoint);
        let parent_vault_digest = hash_vault_tip(&partition_digests);
        let rules_digest = hash_rules_and_spec(&program, egglog_spec);

        let mut engine = DatalogEngine::with_program(program);
        for part in vault.partitions.values() {
            let facts = part.canonical_facts_at(tip_checkpoint);
            for (pred, tuples) in facts {
                for tuple in tuples {
                    engine.add_owned_fact(&pred, tuple);
                }
            }
        }

        let mut session = EgglogSession::with_cost_model(egglog_spec.cost_model.clone());
        *session.datalog_mut() = engine;
        session.add_rewrites(egglog_spec.rewrites.clone());

        let mut candidate_ids = BTreeMap::new();
        for (cid, expr) in &egglog_spec.candidate_exprs {
            let root = session.add_expr(expr);
            candidate_ids.insert(cid.clone(), root);
        }

        let mut probe_ids = BTreeMap::new();
        for probe in &egglog_spec.equivalence_probes {
            let lhs_id = session.add_expr(&probe.lhs);
            let rhs_id = session.add_expr(&probe.rhs);
            probe_ids.insert(probe.probe_id.clone(), (lhs_id, rhs_id));
        }

        let guard_refs: Vec<(&str, usize, &str)> = egglog_spec
            .guard_projections
            .iter()
            .map(|gp| (gp.relation.as_str(), gp.column_index, gp.prefix.as_str()))
            .collect();

        let (datalog_stats, egglog_stats) = session
            .saturate_with_datalog(egglog_spec.saturation_config, &guard_refs)
            .map_err(CounterfactualRebaseError::Stratification)?;

        let db = session.datalog().database();
        let active_claims = relation_set(db, "active_claim");
        let retracted_transitive = relation_set(db, "retracted_transitive");
        let stale_beliefs = relation_set(db, "stale_belief");
        let contradiction_pairs = relation_set(db, "contradiction_pair");
        let resolved_supersessions = relation_set(db, "resolved_supersession");
        let failure_bridges = relation_set(db, "failure_bridge");
        let novel_hypotheses = relation_set(db, "novel_hypothesis");
        let active_guard_tokens = session.guard_facts().clone();

        let mut extracted_exprs = BTreeMap::new();
        for (cid, root) in candidate_ids {
            if let Some((cost, expr)) = session.extract_best(root) {
                extracted_exprs.insert(cid, (cost, expr.to_sexpr()));
            }
        }

        let mut equivalence_results = BTreeMap::new();
        for (pid, (lhs_id, rhs_id)) in probe_ids {
            equivalence_results.insert(pid, session.are_equivalent(lhs_id, rhs_id));
        }

        let output_digest = hash_derivation_output(
            &active_claims,
            &retracted_transitive,
            &stale_beliefs,
            &contradiction_pairs,
            &resolved_supersessions,
            &failure_bridges,
            &novel_hypotheses,
            &active_guard_tokens,
            &extracted_exprs,
            &equivalence_results,
        );
        let derivation_digest = hash_derivation_id(
            FLOATING_TIP_RECONCILE_SCHEMA_V1,
            &parent_vault_digest,
            &rules_digest,
            &output_digest,
        );

        Ok(Self {
            schema_version: FLOATING_TIP_RECONCILE_SCHEMA_V1.to_string(),
            tip_checkpoint,
            parent_vault_digest,
            rules_digest,
            output_digest,
            derivation_digest,
            partition_digests,
            datalog_stats,
            egglog_stats,
            active_claims,
            retracted_transitive,
            stale_beliefs,
            contradiction_pairs,
            resolved_supersessions,
            failure_bridges,
            novel_hypotheses,
            active_guard_tokens,
            extracted_exprs,
            equivalence_results,
        })
    }
}

/// Deterministic belief partition produced by rebasing `reconcile` onto `V_retracted`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RebaseBeliefPartition {
    /// Active claims surviving in `V_retracted`.
    pub active_claims: BTreeSet<Vec<String>>,
    /// All `(entity_id, retraction_root)` tuples derived in `V_retracted`.
    pub retracted_transitive: BTreeSet<Vec<String>>,
    /// Claims that were active in `V_base` and eliminated in `V_retracted`.
    pub newly_retracted_claims: BTreeSet<Vec<String>>,
    /// Novel cross-lab hypotheses surviving in `V_retracted`.
    pub novel_hypotheses: BTreeSet<Vec<String>>,
    /// Novel cross-lab hypotheses present in `V_base` that were eliminated in `V_retracted`.
    pub retracted_hypotheses: BTreeSet<Vec<String>>,
    /// Vault partitions whose canonical fact digest matched `V_base` (early cutoff hits).
    pub early_cutoff_partitions: BTreeSet<String>,
    /// Vault partitions whose canonical fact digest changed in `V_retracted`.
    pub invalidated_partitions: BTreeSet<String>,
    /// Egglog equivalence probes that unified in `V_base` and ceased to unify in `V_retracted`.
    pub retracted_egglog_equivalences: BTreeSet<String>,
    /// Egglog equivalence probes that remained unified in both `V_base` and `V_retracted`.
    pub preserved_egglog_equivalences: BTreeSet<String>,
}

/// Specific stale-belief leakage violation detected by `verify_zero_stale_leakage`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaleLeakageViolation {
    RetractedClaimStillActive {
        claim_id: String,
    },
    RetractedEntityInHypothesis {
        entity_id: String,
        hypothesis: Vec<String>,
    },
    RetractedGuardTokenInEgglog {
        entity_id: String,
        token: String,
    },
    EarlyCutoffDigestMismatch {
        partition_id: String,
        base_digest: String,
        rebased_digest: String,
    },
}

impl fmt::Display for StaleLeakageViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RetractedClaimStillActive { claim_id } => {
                write!(f, "stale belief leak: retracted claim `{claim_id}` still present in active_claims")
            }
            Self::RetractedEntityInHypothesis {
                entity_id,
                hypothesis,
            } => write!(
                f,
                "stale hypothesis leak: retracted entity `{entity_id}` still referenced by novel_hypothesis {hypothesis:?}"
            ),
            Self::RetractedGuardTokenInEgglog { entity_id, token } => write!(
                f,
                "stale egglog guard leak: retracted entity `{entity_id}` leaked into guard token `{token}`"
            ),
            Self::EarlyCutoffDigestMismatch {
                partition_id,
                base_digest,
                rebased_digest,
            } => write!(
                f,
                "early cutoff invariant broken for partition `{partition_id}`: base={base_digest} != rebased={rebased_digest}"
            ),
        }
    }
}

impl std::error::Error for StaleLeakageViolation {}

/// Fail-closed error returned by counterfactual retraction rebasing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CounterfactualRebaseError {
    EmptyField(&'static str),
    Stratification(StratificationError),
    StaleLeakage(StaleLeakageViolation),
}

impl fmt::Display for CounterfactualRebaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyField(field) => {
                write!(f, "counterfactual rebase field `{field}` must be non-empty")
            }
            Self::Stratification(err) => write!(f, "Datalog stratification failed: {err}"),
            Self::StaleLeakage(v) => write!(f, "{v}"),
        }
    }
}

impl std::error::Error for CounterfactualRebaseError {}

/// Complete result of rebasing a floating-tip `reconcile` derivation onto branch parent
/// `V_retracted` after injecting a counterfactual retraction at checkpoint `t`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterfactualRetractionRebase {
    pub retraction_event: CounterfactualRetractionEvent,
    pub target_partition: String,
    pub eval_checkpoint: u64,
    pub full_early_cutoff: bool,
    pub base_derivation: FloatingTipReconcileDerivation,
    pub rebased_derivation: FloatingTipReconcileDerivation,
    pub belief_partition: RebaseBeliefPartition,
}

impl CounterfactualRetractionRebase {
    /// Execute a counterfactual retraction rebase from `base_vault` + `retraction` at `eval_checkpoint`.
    pub fn execute(
        base_vault: &VaultState,
        retraction: CounterfactualRetractionEvent,
        eval_checkpoint: u64,
        extra_rules: &[Rule],
        egglog_spec: &ReconcileEgglogSpec,
    ) -> Result<Self, CounterfactualRebaseError> {
        let base_derivation = FloatingTipReconcileDerivation::evaluate(
            base_vault,
            eval_checkpoint,
            extra_rules,
            egglog_spec,
        )?;

        let (retracted_vault, target_partition) =
            base_vault.with_counterfactual_retraction(&retraction)?;
        let retracted_partition_digests = retracted_vault.partition_digests_at(eval_checkpoint);

        let mut early_cutoff_partitions = BTreeSet::new();
        let mut invalidated_partitions = BTreeSet::new();
        let all_partitions: BTreeSet<&String> = base_derivation
            .partition_digests
            .keys()
            .chain(retracted_partition_digests.keys())
            .collect();
        for pid in all_partitions {
            if base_derivation.partition_digests.get(pid) == retracted_partition_digests.get(pid) {
                early_cutoff_partitions.insert(pid.clone());
            } else {
                invalidated_partitions.insert(pid.clone());
            }
        }

        let full_early_cutoff = invalidated_partitions.is_empty();
        let rebased_derivation = if full_early_cutoff {
            base_derivation.clone()
        } else {
            FloatingTipReconcileDerivation::evaluate(
                &retracted_vault,
                eval_checkpoint,
                extra_rules,
                egglog_spec,
            )?
        };

        let newly_retracted_claims: BTreeSet<Vec<String>> = base_derivation
            .active_claims
            .difference(&rebased_derivation.active_claims)
            .cloned()
            .collect();
        let retracted_hypotheses: BTreeSet<Vec<String>> = base_derivation
            .novel_hypotheses
            .difference(&rebased_derivation.novel_hypotheses)
            .cloned()
            .collect();

        let mut retracted_egglog_equivalences = BTreeSet::new();
        let mut preserved_egglog_equivalences = BTreeSet::new();
        for (probe_id, &was_eq) in &base_derivation.equivalence_results {
            let is_eq = rebased_derivation
                .equivalence_results
                .get(probe_id)
                .copied()
                .unwrap_or(false);
            if was_eq && !is_eq {
                retracted_egglog_equivalences.insert(probe_id.clone());
            } else if was_eq && is_eq {
                preserved_egglog_equivalences.insert(probe_id.clone());
            }
        }

        let belief_partition = RebaseBeliefPartition {
            active_claims: rebased_derivation.active_claims.clone(),
            retracted_transitive: rebased_derivation.retracted_transitive.clone(),
            newly_retracted_claims,
            novel_hypotheses: rebased_derivation.novel_hypotheses.clone(),
            retracted_hypotheses,
            early_cutoff_partitions,
            invalidated_partitions,
            retracted_egglog_equivalences,
            preserved_egglog_equivalences,
        };

        let result = Self {
            retraction_event: retraction,
            target_partition,
            eval_checkpoint,
            full_early_cutoff,
            base_derivation,
            rebased_derivation,
            belief_partition,
        };

        result
            .verify_zero_stale_leakage()
            .map_err(CounterfactualRebaseError::StaleLeakage)?;

        Ok(result)
    }

    /// Fail-closed proof verifying zero stale belief leakage from retracted premises into
    /// active claims, novel hypotheses, Egglog guard tokens, and early-cutoff partitions.
    pub fn verify_zero_stale_leakage(&self) -> Result<(), StaleLeakageViolation> {
        let retracted_entities: BTreeSet<&str> = self
            .belief_partition
            .retracted_transitive
            .iter()
            .filter_map(|tuple| tuple.first().map(String::as_str))
            .collect();

        // 1. No transitively retracted entity may appear as an active claim.
        for claim in &self.belief_partition.active_claims {
            if let Some(claim_id) = claim.first() {
                if retracted_entities.contains(claim_id.as_str()) {
                    return Err(StaleLeakageViolation::RetractedClaimStillActive {
                        claim_id: claim_id.clone(),
                    });
                }
            }
        }

        // 2. No transitively retracted failure_mode or mechanism may appear in novel_hypotheses.
        for hyp in &self.belief_partition.novel_hypotheses {
            if let Some(fail_mode) = hyp.get(1) {
                if retracted_entities.contains(fail_mode.as_str()) {
                    return Err(StaleLeakageViolation::RetractedEntityInHypothesis {
                        entity_id: fail_mode.clone(),
                        hypothesis: hyp.clone(),
                    });
                }
            }
            if let Some(mech) = hyp.get(3) {
                if retracted_entities.contains(mech.as_str()) {
                    return Err(StaleLeakageViolation::RetractedEntityInHypothesis {
                        entity_id: mech.clone(),
                        hypothesis: hyp.clone(),
                    });
                }
            }
        }

        // 3. No `claim:<retracted_id>` guard token may leak into Egglog saturation.
        for entity_id in &retracted_entities {
            let claim_token = format!("claim:{entity_id}");
            if self
                .rebased_derivation
                .active_guard_tokens
                .contains(&claim_token)
            {
                return Err(StaleLeakageViolation::RetractedGuardTokenInEgglog {
                    entity_id: (*entity_id).to_string(),
                    token: claim_token,
                });
            }
        }

        // 4. Every early-cutoff partition must have bit-exact canonical digest parity with V_base.
        for pid in &self.belief_partition.early_cutoff_partitions {
            let base_d = self
                .base_derivation
                .partition_digests
                .get(pid)
                .cloned()
                .unwrap_or_default();
            let rebased_d = self
                .rebased_derivation
                .partition_digests
                .get(pid)
                .cloned()
                .unwrap_or_default();
            if base_d != rebased_d {
                return Err(StaleLeakageViolation::EarlyCutoffDigestMismatch {
                    partition_id: pid.clone(),
                    base_digest: base_d,
                    rebased_digest: rebased_d,
                });
            }
        }

        Ok(())
    }
}

fn relation_set(db: &crate::onix_egglog::Database, pred: &str) -> BTreeSet<Vec<String>> {
    db.relation(pred).cloned().unwrap_or_default()
}

fn push_len_prefixed(buf: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    buf.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    buf.extend_from_slice(bytes);
}

fn hash_partition_facts(
    partition_id: &str,
    facts: &BTreeMap<String, BTreeSet<Vec<String>>>,
) -> String {
    let mut buf = Vec::new();
    push_len_prefixed(&mut buf, PARTITION_FACTS_DOMAIN_V1);
    push_len_prefixed(&mut buf, partition_id);
    buf.extend_from_slice(&(facts.len() as u64).to_be_bytes());
    for (pred, tuples) in facts {
        push_len_prefixed(&mut buf, pred);
        buf.extend_from_slice(&(tuples.len() as u64).to_be_bytes());
        for tuple in tuples {
            buf.extend_from_slice(&(tuple.len() as u64).to_be_bytes());
            for field in tuple {
                push_len_prefixed(&mut buf, field);
            }
        }
    }
    sha256_hex(&buf)
}

fn hash_vault_tip(partition_digests: &BTreeMap<String, String>) -> String {
    let mut buf = Vec::new();
    push_len_prefixed(&mut buf, VAULT_TIP_DOMAIN_V1);
    buf.extend_from_slice(&(partition_digests.len() as u64).to_be_bytes());
    for (pid, digest) in partition_digests {
        push_len_prefixed(&mut buf, pid);
        push_len_prefixed(&mut buf, digest);
    }
    sha256_hex(&buf)
}

fn hash_rules_and_spec(program: &Program, spec: &ReconcileEgglogSpec) -> String {
    let mut buf = Vec::new();
    push_len_prefixed(&mut buf, RULES_DOMAIN_V1);

    // Canonicalize Datalog rules via sorted Souffle export on empty EDB.
    let empty_db = crate::onix_egglog::Database::new();
    push_len_prefixed(&mut buf, &program.export_dl(&empty_db));

    // Canonicalize Egglog rewrites sorted by (name, lhs, rhs, required_facts).
    let mut rewrite_rows: Vec<(String, String, String, Vec<String>)> = spec
        .rewrites
        .iter()
        .map(|r| {
            let mut req = r.required_facts.clone();
            req.sort();
            (
                r.name.clone(),
                r.lhs.to_egg_sexpr(),
                r.rhs.to_egg_sexpr(),
                req,
            )
        })
        .collect();
    rewrite_rows.sort();
    buf.extend_from_slice(&(rewrite_rows.len() as u64).to_be_bytes());
    for (name, lhs, rhs, req) in &rewrite_rows {
        push_len_prefixed(&mut buf, name);
        push_len_prefixed(&mut buf, lhs);
        push_len_prefixed(&mut buf, rhs);
        buf.extend_from_slice(&(req.len() as u64).to_be_bytes());
        for tok in req {
            push_len_prefixed(&mut buf, tok);
        }
    }

    // Canonicalize guard projections (sorted & deduplicated).
    let sorted_guards: BTreeSet<&GuardProjection> = spec.guard_projections.iter().collect();
    buf.extend_from_slice(&(sorted_guards.len() as u64).to_be_bytes());
    for gp in sorted_guards {
        push_len_prefixed(&mut buf, &gp.relation);
        buf.extend_from_slice(&(gp.column_index as u64).to_be_bytes());
        push_len_prefixed(&mut buf, &gp.prefix);
    }

    // Canonicalize candidate expressions.
    buf.extend_from_slice(&(spec.candidate_exprs.len() as u64).to_be_bytes());
    for (cid, expr) in &spec.candidate_exprs {
        push_len_prefixed(&mut buf, cid);
        push_len_prefixed(&mut buf, &expr.to_sexpr());
    }

    // Canonicalize equivalence probes sorted by probe_id.
    let mut probes: Vec<(&str, String, String)> = spec
        .equivalence_probes
        .iter()
        .map(|p| (p.probe_id.as_str(), p.lhs.to_sexpr(), p.rhs.to_sexpr()))
        .collect();
    probes.sort();
    buf.extend_from_slice(&(probes.len() as u64).to_be_bytes());
    for (pid, lhs, rhs) in probes {
        push_len_prefixed(&mut buf, pid);
        push_len_prefixed(&mut buf, &lhs);
        push_len_prefixed(&mut buf, &rhs);
    }

    sha256_hex(&buf)
}

#[allow(clippy::too_many_arguments)]
fn hash_derivation_output(
    active_claims: &BTreeSet<Vec<String>>,
    retracted_transitive: &BTreeSet<Vec<String>>,
    stale_beliefs: &BTreeSet<Vec<String>>,
    contradiction_pairs: &BTreeSet<Vec<String>>,
    resolved_supersessions: &BTreeSet<Vec<String>>,
    failure_bridges: &BTreeSet<Vec<String>>,
    novel_hypotheses: &BTreeSet<Vec<String>>,
    active_guard_tokens: &BTreeSet<String>,
    extracted_exprs: &BTreeMap<String, (u64, String)>,
    equivalence_results: &BTreeMap<String, bool>,
) -> String {
    let mut buf = Vec::new();
    push_len_prefixed(&mut buf, OUTPUT_DOMAIN_V1);

    let relations: [(&str, &BTreeSet<Vec<String>>); 7] = [
        ("active_claim", active_claims),
        ("retracted_transitive", retracted_transitive),
        ("stale_belief", stale_beliefs),
        ("contradiction_pair", contradiction_pairs),
        ("resolved_supersession", resolved_supersessions),
        ("failure_bridge", failure_bridges),
        ("novel_hypothesis", novel_hypotheses),
    ];
    for (label, set) in relations {
        push_len_prefixed(&mut buf, label);
        buf.extend_from_slice(&(set.len() as u64).to_be_bytes());
        for tuple in set {
            buf.extend_from_slice(&(tuple.len() as u64).to_be_bytes());
            for field in tuple {
                push_len_prefixed(&mut buf, field);
            }
        }
    }

    push_len_prefixed(&mut buf, "active_guard_tokens");
    buf.extend_from_slice(&(active_guard_tokens.len() as u64).to_be_bytes());
    for tok in active_guard_tokens {
        push_len_prefixed(&mut buf, tok);
    }

    push_len_prefixed(&mut buf, "extracted_exprs");
    buf.extend_from_slice(&(extracted_exprs.len() as u64).to_be_bytes());
    for (cid, (cost, sexpr)) in extracted_exprs {
        push_len_prefixed(&mut buf, cid);
        buf.extend_from_slice(&cost.to_be_bytes());
        push_len_prefixed(&mut buf, sexpr);
    }

    push_len_prefixed(&mut buf, "equivalence_results");
    buf.extend_from_slice(&(equivalence_results.len() as u64).to_be_bytes());
    for (pid, &eq) in equivalence_results {
        push_len_prefixed(&mut buf, pid);
        buf.push(u8::from(eq));
    }

    sha256_hex(&buf)
}

fn hash_derivation_id(
    schema_version: &str,
    parent_vault_digest: &str,
    rules_digest: &str,
    output_digest: &str,
) -> String {
    let mut buf = Vec::new();
    push_len_prefixed(&mut buf, DERIVATION_ID_DOMAIN_V1);
    push_len_prefixed(&mut buf, schema_version);
    push_len_prefixed(&mut buf, parent_vault_digest);
    push_len_prefixed(&mut buf, rules_digest);
    push_len_prefixed(&mut buf, output_digest);
    sha256_hex(&buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::onix_egglog::Pat;

    fn sample_multi_partition_vault() -> (VaultState, ReconcileEgglogSpec) {
        let mut vault = VaultState::new();

        // Partition A: rsi-lab (premise -> derived verdict -> mechanism bridge)
        let mut rsi_part = VaultPartition::new("vault:rsi-lab");
        rsi_part
            .add_claim(VaultClaim {
                claim_id: "claim-r13-base".into(),
                lab: "rsi-lab".into(),
                topic: "val_parity_compounding".into(),
                verdict: "ADVANCE".into(),
                polarity: "positive".into(),
                evidence_ref: "rsi-lab/docs/vault/r13.adoc".into(),
                checkpoint: 1,
            })
            .add_claim(VaultClaim {
                claim_id: "claim-e2-derived".into(),
                lab: "rsi-lab".into(),
                topic: "end_to_end_compounding".into(),
                verdict: "ADVANCE".into(),
                polarity: "positive".into(),
                evidence_ref: "rsi-lab/docs/vault/e2.adoc".into(),
                checkpoint: 2,
            })
            .add_claim(VaultClaim {
                claim_id: "claim-summary-2hop".into(),
                lab: "rsi-lab".into(),
                topic: "old_line_summary".into(),
                verdict: "ADVANCE".into(),
                polarity: "positive".into(),
                evidence_ref: "rsi-lab/docs/vault/summary.adoc".into(),
                checkpoint: 2,
            })
            .add_dependency("claim-e2-derived", "claim-r13-base", 2)
            .add_dependency("claim-summary-2hop", "claim-e2-derived", 2)
            .add_failure_mode(VaultFailureMode {
                fail_lab: "rsi-lab".into(),
                fail_mode: "fm-defer-drift".into(),
                cap_tag: "legacy_defer_cap".into(),
                fail_ref: "rsi-lab/docs/vault/r13.adoc".into(),
                checkpoint: 2,
            })
            .add_dependency("fm-defer-drift", "claim-r13-base", 2);

        // Partition B: memory-lab (mechanism for rsi-lab's failure mode, plus unaffected claim)
        let mut mem_part = VaultPartition::new("vault:memory-lab");
        mem_part
            .add_claim(VaultClaim {
                claim_id: "claim-bitemporal-clean".into(),
                lab: "memory-lab".into(),
                topic: "bitemporal_snapshot_isolation".into(),
                verdict: "PASS".into(),
                polarity: "positive".into(),
                evidence_ref: "memory-lab/evidence/bitemporal.json".into(),
                checkpoint: 1,
            })
            .add_mechanism(VaultMechanism {
                mech_lab: "memory-lab".into(),
                mechanism: "mech-lineage-retract".into(),
                cap_tag: "legacy_defer_cap".into(),
                evidence_ref: "memory-lab/evidence/erratum.json".into(),
                checkpoint: 2,
            })
            .add_failure_mode(VaultFailureMode {
                fail_lab: "memory-lab".into(),
                fail_mode: "fm-cold-index".into(),
                cap_tag: "early_cutoff_cap".into(),
                fail_ref: "memory-lab/evidence/index.json".into(),
                checkpoint: 2,
            });

        // Partition C: compiler-lab (completely unrelated partition -> MUST hit early cutoff)
        let mut comp_part = VaultPartition::new("vault:compiler-lab");
        comp_part
            .add_claim(VaultClaim {
                claim_id: "claim-egraph-bv64".into(),
                lab: "compiler-lab".into(),
                topic: "bv64_certified_lowering".into(),
                verdict: "PASS".into(),
                polarity: "positive".into(),
                evidence_ref: "compiler-lab/evidence/bv64.json".into(),
                checkpoint: 1,
            })
            .add_mechanism(VaultMechanism {
                mech_lab: "compiler-lab".into(),
                mechanism: "mech-content-hash-cutoff".into(),
                cap_tag: "early_cutoff_cap".into(),
                evidence_ref: "compiler-lab/evidence/cutoff.json".into(),
                checkpoint: 2,
            });

        vault
            .insert_partition(rsi_part)
            .insert_partition(mem_part)
            .insert_partition(comp_part);

        // Egglog spec with one rewrite guarded by the retractable RSI claim and one guarded
        // by the unrelated compiler-lab claim.
        let mut cost = CostModel::with_default_cost(10);
        cost.set_op_cost("compose", 30)
            .set_op_cost("fused_r13_pipeline", 6)
            .set_op_cost("fused_bv64_pipeline", 6)
            .set_op_cost("x", 1)
            .set_op_cost("y", 1);

        let v = Pat::var;
        let a = Pat::app;

        let rewrites = vec![
            RewriteRule {
                name: "fuse-r13-when-claim-active".into(),
                lhs: a("compose", vec![v("a"), v("b")]),
                rhs: a("fused_r13_pipeline", vec![v("a"), v("b")]),
                required_facts: vec![
                    "claim:claim-e2-derived".into(),
                    "cap:legacy_defer_cap".into(),
                ],
                rationale: "Valid only while derived e2 compounding claim & hypothesis are active"
                    .into(),
            },
            RewriteRule {
                name: "fuse-bv64-when-compiler-claim-active".into(),
                lhs: a("lower_bv", vec![v("a")]),
                rhs: a("fused_bv64_pipeline", vec![v("a")]),
                required_facts: vec!["claim:claim-egraph-bv64".into()],
                rationale: "Unaffected compiler-lab equivalence law".into(),
            },
        ];

        let mut candidate_exprs = BTreeMap::new();
        candidate_exprs.insert(
            "cand-r13".into(),
            RecExpr::app("compose", vec![RecExpr::atom("x"), RecExpr::atom("y")]),
        );
        candidate_exprs.insert(
            "cand-bv64".into(),
            RecExpr::app("lower_bv", vec![RecExpr::atom("x")]),
        );

        let equivalence_probes = vec![
            EgglogEquivalenceProbe {
                probe_id: "probe-r13-fusion".into(),
                lhs: RecExpr::app("compose", vec![RecExpr::atom("x"), RecExpr::atom("y")]),
                rhs: RecExpr::app(
                    "fused_r13_pipeline",
                    vec![RecExpr::atom("x"), RecExpr::atom("y")],
                ),
            },
            EgglogEquivalenceProbe {
                probe_id: "probe-bv64-fusion".into(),
                lhs: RecExpr::app("lower_bv", vec![RecExpr::atom("x")]),
                rhs: RecExpr::app("fused_bv64_pipeline", vec![RecExpr::atom("x")]),
            },
        ];

        let egglog_spec = ReconcileEgglogSpec {
            rewrites,
            guard_projections: vec![
                GuardProjection::new("active_claim", 0, "claim:"),
                GuardProjection::new("novel_hypothesis", 4, "cap:"),
            ],
            candidate_exprs,
            equivalence_probes,
            cost_model: cost,
            saturation_config: SaturationConfig::new(8, 1024),
        };

        (vault, egglog_spec)
    }

    #[test]
    fn counterfactual_retraction_propagates_transitively_through_datalog_and_egglog() {
        let (vault, spec) = sample_multi_partition_vault();
        let retraction = CounterfactualRetractionEvent {
            event_id: "retract-r13-legacy-defer".into(),
            target_entity_id: "claim-r13-base".into(),
            checkpoint: 3,
            partition_id: None, // auto-resolved to vault:rsi-lab
            reason: "legacy_defer_retracted".into(),
        };

        let rebase = CounterfactualRetractionRebase::execute(&vault, retraction, 3, &[], &spec)
            .expect("counterfactual rebase succeeds with zero stale leakage");

        assert_eq!(rebase.target_partition, "vault:rsi-lab");
        assert!(!rebase.full_early_cutoff);

        // In V_base, all 5 claims, both novel hypotheses, and both Egglog probes were active/unified.
        assert_eq!(rebase.base_derivation.active_claims.len(), 5);
        assert_eq!(rebase.base_derivation.novel_hypotheses.len(), 2);
        assert!(rebase.base_derivation.equivalence_results["probe-r13-fusion"]);
        assert!(rebase.base_derivation.equivalence_results["probe-bv64-fusion"]);
        assert_eq!(
            rebase.base_derivation.extracted_exprs["cand-r13"].1,
            "(fused_r13_pipeline x y)"
        );

        // In V_retracted:
        // 1) Datalog transitive retraction removes claim-r13-base, claim-e2-derived (1-hop),
        //    claim-summary-2hop (2-hop), and fm-defer-drift!
        let retr_entities: BTreeSet<&str> = rebase
            .belief_partition
            .retracted_transitive
            .iter()
            .map(|t| t[0].as_str())
            .collect();
        assert!(retr_entities.contains("claim-r13-base"));
        assert!(retr_entities.contains("claim-e2-derived"));
        assert!(retr_entities.contains("claim-summary-2hop"));
        assert!(retr_entities.contains("fm-defer-drift"));

        // Active claims drop from 5 to 2 (only unaffected memory-lab & compiler-lab claims survive).
        let active_ids: BTreeSet<&str> = rebase
            .belief_partition
            .active_claims
            .iter()
            .map(|t| t[0].as_str())
            .collect();
        assert_eq!(active_ids.len(), 2);
        assert!(active_ids.contains("claim-bitemporal-clean"));
        assert!(active_ids.contains("claim-egraph-bv64"));
        assert_eq!(rebase.belief_partition.newly_retracted_claims.len(), 3);

        // Novel hypothesis resting on fm-defer-drift is eliminated; unaffected hypothesis survives.
        assert_eq!(rebase.belief_partition.novel_hypotheses.len(), 1);
        assert_eq!(rebase.belief_partition.retracted_hypotheses.len(), 1);
        assert!(rebase
            .belief_partition
            .novel_hypotheses
            .iter()
            .all(|h| h[1] == "fm-cold-index" && h[3] == "mech-content-hash-cutoff"));

        // 2) Egglog equivalence classes: r13 fusion NO LONGER unifies, extraction reverts to unfused!
        assert!(!rebase.rebased_derivation.equivalence_results["probe-r13-fusion"]);
        assert_eq!(
            rebase.rebased_derivation.extracted_exprs["cand-r13"].1,
            "(compose x y)"
        );
        assert!(rebase
            .belief_partition
            .retracted_egglog_equivalences
            .contains("probe-r13-fusion"));

        // Unaffected Egglog equivalence class stays fused!
        assert!(rebase.rebased_derivation.equivalence_results["probe-bv64-fusion"]);
        assert_eq!(
            rebase.rebased_derivation.extracted_exprs["cand-bv64"].1,
            "(fused_bv64_pipeline x)"
        );
        assert!(rebase
            .belief_partition
            .preserved_egglog_equivalences
            .contains("probe-bv64-fusion"));

        // Explicit zero stale belief leakage verification passes.
        assert!(rebase.verify_zero_stale_leakage().is_ok());
    }

    #[test]
    fn unrelated_vault_partitions_hit_early_cutoff_and_future_retraction_short_circuits() {
        let (vault, spec) = sample_multi_partition_vault();
        let retraction = CounterfactualRetractionEvent {
            event_id: "retract-r13".into(),
            target_entity_id: "claim-r13-base".into(),
            checkpoint: 3,
            partition_id: None,
            reason: "erratum".into(),
        };

        let rebase = CounterfactualRetractionRebase::execute(&vault, retraction, 3, &[], &spec)
            .expect("rebase succeeds");

        // Unrelated partitions vault:memory-lab and vault:compiler-lab hit early cutoff!
        assert!(rebase
            .belief_partition
            .early_cutoff_partitions
            .contains("vault:memory-lab"));
        assert!(rebase
            .belief_partition
            .early_cutoff_partitions
            .contains("vault:compiler-lab"));
        assert!(!rebase
            .belief_partition
            .early_cutoff_partitions
            .contains("vault:rsi-lab"));
        assert_eq!(
            rebase.belief_partition.invalidated_partitions,
            BTreeSet::from(["vault:rsi-lab".to_string()])
        );
        assert_eq!(
            rebase.base_derivation.partition_digests["vault:compiler-lab"],
            rebase.rebased_derivation.partition_digests["vault:compiler-lab"]
        );

        // Retraction scheduled AFTER eval_checkpoint hits 100% early cutoff with identical digest.
        let future_retraction = CounterfactualRetractionEvent {
            event_id: "retract-r13-future".into(),
            target_entity_id: "claim-r13-base".into(),
            checkpoint: 99,
            partition_id: None,
            reason: "future_checkpoint".into(),
        };
        let noop_rebase =
            CounterfactualRetractionRebase::execute(&vault, future_retraction, 3, &[], &spec)
                .expect("future retraction hits full early cutoff");
        assert!(noop_rebase.full_early_cutoff);
        assert!(noop_rebase
            .belief_partition
            .invalidated_partitions
            .is_empty());
        assert_eq!(
            noop_rebase.belief_partition.early_cutoff_partitions.len(),
            3
        );
        assert_eq!(
            noop_rebase.base_derivation.derivation_digest,
            noop_rebase.rebased_derivation.derivation_digest
        );
    }

    #[test]
    fn floating_tip_derivation_digest_is_invariant_across_replays_and_input_order() {
        let (vault_a, spec_a) = sample_multi_partition_vault();
        let deriv_1 = FloatingTipReconcileDerivation::evaluate(&vault_a, 3, &[], &spec_a)
            .expect("first eval");
        let deriv_2 = FloatingTipReconcileDerivation::evaluate(&vault_a, 3, &[], &spec_a)
            .expect("second eval");
        assert_eq!(deriv_1, deriv_2);
        assert_eq!(deriv_1.derivation_digest.len(), 64);

        // Build an equivalent vault with reversed insertion order for claims, partitions, and rewrites.
        let mut vault_b = VaultState::new();
        for (_, part) in vault_a.partitions.iter().rev() {
            let mut p = part.clone();
            p.claims.reverse();
            p.dependencies.reverse();
            p.failure_modes.reverse();
            p.mechanisms.reverse();
            vault_b.insert_partition(p);
        }
        let mut spec_b = spec_a.clone();
        spec_b.rewrites.reverse();
        spec_b.guard_projections.reverse();
        spec_b.equivalence_probes.reverse();

        let deriv_b = FloatingTipReconcileDerivation::evaluate(&vault_b, 3, &[], &spec_b)
            .expect("permuted eval");

        assert_eq!(deriv_1.parent_vault_digest, deriv_b.parent_vault_digest);
        assert_eq!(deriv_1.rules_digest, deriv_b.rules_digest);
        assert_eq!(deriv_1.output_digest, deriv_b.output_digest);
        assert_eq!(deriv_1.derivation_digest, deriv_b.derivation_digest);
        assert_eq!(deriv_1.partition_digests, deriv_b.partition_digests);
    }

    #[test]
    fn verify_zero_stale_leakage_rejects_leaked_claim_hypothesis_and_egglog_guard() {
        let (vault, spec) = sample_multi_partition_vault();
        let retraction = CounterfactualRetractionEvent {
            event_id: "retract-r13".into(),
            target_entity_id: "claim-r13-base".into(),
            checkpoint: 3,
            partition_id: None,
            reason: "erratum".into(),
        };
        let base_rebase =
            CounterfactualRetractionRebase::execute(&vault, retraction, 3, &[], &spec)
                .expect("clean rebase");

        // Tamper 1: leak retracted derived claim back into active_claims.
        let mut leaked_claim = base_rebase.clone();
        leaked_claim.belief_partition.active_claims.insert(vec![
            "claim-e2-derived".into(),
            "rsi-lab".into(),
            "end_to_end_compounding".into(),
            "ADVANCE".into(),
            "positive".into(),
            "rsi-lab/docs/vault/e2.adoc".into(),
        ]);
        assert!(matches!(
            leaked_claim.verify_zero_stale_leakage(),
            Err(StaleLeakageViolation::RetractedClaimStillActive { ref claim_id })
                if claim_id == "claim-e2-derived"
        ));

        // Tamper 2: leak retracted failure_mode back into novel_hypotheses.
        let mut leaked_hyp = base_rebase.clone();
        leaked_hyp.belief_partition.novel_hypotheses.insert(vec![
            "rsi-lab".into(),
            "fm-defer-drift".into(),
            "memory-lab".into(),
            "mech-lineage-retract".into(),
            "legacy_defer_cap".into(),
            "memory-lab/evidence/erratum.json".into(),
        ]);
        assert!(matches!(
            leaked_hyp.verify_zero_stale_leakage(),
            Err(StaleLeakageViolation::RetractedEntityInHypothesis { ref entity_id, .. })
                if entity_id == "fm-defer-drift"
        ));

        // Tamper 3: leak retracted claim guard token into Egglog session.
        let mut leaked_guard = base_rebase;
        leaked_guard
            .rebased_derivation
            .active_guard_tokens
            .insert("claim:claim-e2-derived".into());
        assert!(matches!(
            leaked_guard.verify_zero_stale_leakage(),
            Err(StaleLeakageViolation::RetractedGuardTokenInEgglog { ref entity_id, .. })
                if entity_id == "claim-e2-derived"
        ));
    }
}
