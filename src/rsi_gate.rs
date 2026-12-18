//! Deterministic RSI Statistical-Governance & Causal-Inheritance Gate (`AGENTS.md §1, §2, §7`).
//!
//! Pure functional core (zero external crates, `#![forbid(unsafe_code)]`, zero panics):
//! - Exact arbitrary-precision integer one-sided paired McNemar binomial test (`BigUint` tail sum / `2^n`),
//! - Strict aggregate-only firewall rejecting per-task trajectory or hidden-vector keys,
//! - Alpha-budget accounting (`existing_campaign_alpha_spent == 0.0`),
//! - `G0` live-smoke harness health, rule-kill (`<= 25%`), and DEV baseline band (`15%–70%`) gates,
//! - Multi-generation (`G0* -> G1 -> G2`) lineage, fresh-process reload, `OOF_36` 0-loss retention,
//!   and matched-budget causal-inheritance controls (`frozen_G0_fork`, `placebo_fork`),
//! - Blind single-use external lockbox gating (`WeightRsiConfirmed` ONLY when blind lockbox
//!   passed AND 2nd replay refusal is verified),
//! - Tamper-evident SHA-256 receipt sealing & independent verification.

use crate::json::{parse_json, JsonValue};
use crate::mneme_ingest::assert_no_host_paths;
use crate::sha256::sha256_hex;
use std::collections::BTreeMap;

pub const RSI_GATE_SCHEMA: &str = "research-lab.rsi-campaign-gate.v1";

/// Forbidden per-task / trajectory / hidden-vector keys rejected by the aggregate-only firewall.
pub const FORBIDDEN_NON_AGGREGATE_KEYS: &[&str] = &[
    "eval_rows",
    "rows",
    "raw_token_ids",
    "raw_output",
    "generated_code",
    "per_task_outputs",
    "per_task_ok",
    "per_id_ok",
    "trajectories",
    "trajectory",
    "hidden_vectors",
    "hidden_outputs",
    "reference_ssa",
    "reference_code",
    "sealed_answers",
    "prompt_text",
    "completion_text",
];

/// Exhaustive typed verdict enum for an RSI campaign gate evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RsiVerdict {
    WeightRsiConfirmed,
    ReadyForExternalLockbox,
    HoldStayDev,
    VoidHarnessDefect,
}

impl RsiVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            RsiVerdict::WeightRsiConfirmed => "WEIGHT_RSI_CONFIRMED",
            RsiVerdict::ReadyForExternalLockbox => "READY_FOR_EXTERNAL_LOCKBOX",
            RsiVerdict::HoldStayDev => "HOLD_STAY_DEV",
            RsiVerdict::VoidHarnessDefect => "VOID_HARNESS_DEFECT",
        }
    }

    /// Exit code convention for CLI / Lattice DAG condition integration.
    pub fn exit_code(self) -> u8 {
        match self {
            RsiVerdict::WeightRsiConfirmed | RsiVerdict::ReadyForExternalLockbox => 0,
            RsiVerdict::HoldStayDev => 2,
            RsiVerdict::VoidHarnessDefect => 3,
        }
    }

    /// Whether a `COMPLETE` marker should be published for this verdict.
    /// `VoidHarnessDefect` fails closed and omits `COMPLETE`.
    pub fn emits_complete_marker(self) -> bool {
        match self {
            RsiVerdict::WeightRsiConfirmed
            | RsiVerdict::ReadyForExternalLockbox
            | RsiVerdict::HoldStayDev => true,
            RsiVerdict::VoidHarnessDefect => false,
        }
    }
}

/// Severity tier of a gate failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureSeverity {
    /// Voids the entire campaign run (`VoidHarnessDefect`).
    VoidHarness,
    /// Valid measurement, but promotion / confirmation criteria not yet met (`HoldStayDev`).
    HoldGate,
}

impl FailureSeverity {
    pub fn as_str(self) -> &'static str {
        match self {
            FailureSeverity::VoidHarness => "void_harness",
            FailureSeverity::HoldGate => "hold_gate",
        }
    }
}

/// Exhaustive typed error codes for RSI statistical-governance and instrument invariants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateFailureCode {
    TeacherCallsNonZero,
    ExistingCampaignAlphaSpent,
    WaveAlphaBudgetInvalid,
    PositiveControlFailed,
    ThinkTruncationExceeded,
    AnswerTruncationExceeded,
    OutputDistinctnessTooLow,
    StageCapDivergence,
    VerifierNotInRepo,
    RedteamErrorCodesNotExact,
    SplitOverlapDetected,
    RuleKillExceeded,
    BaselineBandOutOfRange,
    InvalidCheckpointDigest,
    MissingG1Generation,
    MissingG2Generation,
    CheckpointHashNotMutated,
    ParentLineageMismatch,
    FreshProcessReloadMissing,
    Oof36RetentionRegression,
    G1VsG0NotSignificant,
    G2CompoundingNotProven,
    MissingFrozenG0Control,
    FrozenG0BudgetUnmatched,
    CausalInheritanceOverFrozenG0Failed,
    MissingPlaceboControl,
    PlaceboControlNotBeaten,
    LockboxExpectedNotStripped,
    LockboxAggregateOnlyUnverified,
    LockboxReplayRefusalUnverified,
    LockboxNotPassed,
    LockboxMcNemarNotSignificant,
}

impl GateFailureCode {
    pub fn as_str(self) -> &'static str {
        match self {
            GateFailureCode::TeacherCallsNonZero => "E_TEACHER_CALLS_NONZERO",
            GateFailureCode::ExistingCampaignAlphaSpent => "E_EXISTING_CAMPAIGN_ALPHA_SPENT",
            GateFailureCode::WaveAlphaBudgetInvalid => "E_WAVE_ALPHA_BUDGET_INVALID",
            GateFailureCode::PositiveControlFailed => "E_VOID_POSITIVE_CONTROL_FAILED",
            GateFailureCode::ThinkTruncationExceeded => "E_VOID_THINK_TRUNCATION_EXCEEDED",
            GateFailureCode::AnswerTruncationExceeded => "E_VOID_ANSWER_TRUNCATION_EXCEEDED",
            GateFailureCode::OutputDistinctnessTooLow => "E_VOID_OUTPUT_DISTINCTNESS_LOW",
            GateFailureCode::StageCapDivergence => "E_VOID_STAGE_CAP_DIVERGENCE",
            GateFailureCode::VerifierNotInRepo => "E_VOID_VERIFIER_NOT_IN_REPO",
            GateFailureCode::RedteamErrorCodesNotExact => "E_VOID_REDTEAM_CODES_INEXACT",
            GateFailureCode::SplitOverlapDetected => "E_VOID_SPLIT_OVERLAP",
            GateFailureCode::RuleKillExceeded => "E_VOID_RULE_SOLVABLE",
            GateFailureCode::BaselineBandOutOfRange => "E_VOID_BASELINE_BAND_OUT_OF_RANGE",
            GateFailureCode::InvalidCheckpointDigest => "E_INVALID_CHECKPOINT_DIGEST",
            GateFailureCode::MissingG1Generation => "E_MISSING_G1_GENERATION",
            GateFailureCode::MissingG2Generation => "E_MISSING_G2_GENERATION",
            GateFailureCode::CheckpointHashNotMutated => "E_CHECKPOINT_HASH_UNCHANGED",
            GateFailureCode::ParentLineageMismatch => "E_PARENT_LINEAGE_MISMATCH",
            GateFailureCode::FreshProcessReloadMissing => "E_FRESH_PROCESS_RELOAD_MISSING",
            GateFailureCode::Oof36RetentionRegression => "E_OOF36_RETENTION_LOSS",
            GateFailureCode::G1VsG0NotSignificant => "E_G1_VS_G0_NOT_SIGNIFICANT",
            GateFailureCode::G2CompoundingNotProven => "E_G2_COMPOUNDING_NOT_PROVEN",
            GateFailureCode::MissingFrozenG0Control => "E_MISSING_FROZEN_G0_CONTROL",
            GateFailureCode::FrozenG0BudgetUnmatched => "E_FROZEN_G0_BUDGET_UNMATCHED",
            GateFailureCode::CausalInheritanceOverFrozenG0Failed => {
                "E_CAUSAL_INHERITANCE_FROZEN_G0_FAILED"
            }
            GateFailureCode::MissingPlaceboControl => "E_MISSING_PLACEBO_CONTROL",
            GateFailureCode::PlaceboControlNotBeaten => "E_PLACEBO_CONTROL_NOT_BEATEN",
            GateFailureCode::LockboxExpectedNotStripped => "E_VOID_LOCKBOX_EXPECTED_NOT_STRIPPED",
            GateFailureCode::LockboxAggregateOnlyUnverified => "E_VOID_LOCKBOX_NOT_AGGREGATE_ONLY",
            GateFailureCode::LockboxReplayRefusalUnverified => {
                "E_LOCKBOX_REPLAY_REFUSAL_UNVERIFIED"
            }
            GateFailureCode::LockboxNotPassed => "E_LOCKBOX_NOT_PASSED",
            GateFailureCode::LockboxMcNemarNotSignificant => "E_LOCKBOX_MCNEMAR_NOT_SIGNIFICANT",
        }
    }

    pub fn severity(self) -> FailureSeverity {
        match self {
            GateFailureCode::TeacherCallsNonZero
            | GateFailureCode::ExistingCampaignAlphaSpent
            | GateFailureCode::WaveAlphaBudgetInvalid
            | GateFailureCode::PositiveControlFailed
            | GateFailureCode::ThinkTruncationExceeded
            | GateFailureCode::AnswerTruncationExceeded
            | GateFailureCode::OutputDistinctnessTooLow
            | GateFailureCode::StageCapDivergence
            | GateFailureCode::VerifierNotInRepo
            | GateFailureCode::RedteamErrorCodesNotExact
            | GateFailureCode::SplitOverlapDetected
            | GateFailureCode::RuleKillExceeded
            | GateFailureCode::BaselineBandOutOfRange
            | GateFailureCode::InvalidCheckpointDigest
            | GateFailureCode::LockboxExpectedNotStripped
            | GateFailureCode::LockboxAggregateOnlyUnverified => FailureSeverity::VoidHarness,
            GateFailureCode::MissingG1Generation
            | GateFailureCode::MissingG2Generation
            | GateFailureCode::CheckpointHashNotMutated
            | GateFailureCode::ParentLineageMismatch
            | GateFailureCode::FreshProcessReloadMissing
            | GateFailureCode::Oof36RetentionRegression
            | GateFailureCode::G1VsG0NotSignificant
            | GateFailureCode::G2CompoundingNotProven
            | GateFailureCode::MissingFrozenG0Control
            | GateFailureCode::FrozenG0BudgetUnmatched
            | GateFailureCode::CausalInheritanceOverFrozenG0Failed
            | GateFailureCode::MissingPlaceboControl
            | GateFailureCode::PlaceboControlNotBeaten
            | GateFailureCode::LockboxReplayRefusalUnverified
            | GateFailureCode::LockboxNotPassed
            | GateFailureCode::LockboxMcNemarNotSignificant => FailureSeverity::HoldGate,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateFailure {
    pub code: GateFailureCode,
    pub severity: FailureSeverity,
    pub detail: String,
}

/// Configurable statistical governance thresholds (defaults match `AGENTS.md §2, §7`).
#[derive(Debug, Clone, PartialEq)]
pub struct RsiGatePolicy {
    pub max_mcnemar_p1: f64,
    pub max_lockbox_mcnemar_p1: f64,
    pub max_rule_kill_rate: f64,
    pub min_baseline_dev_rate: f64,
    pub max_baseline_dev_rate: f64,
    pub min_positive_control_rate: f64,
    pub max_think_truncation_rate: f64,
    pub max_answer_truncation_rate: f64,
    pub min_distinct_output_ratio: f64,
    pub max_oof_gross_losses: u64,
}

impl Default for RsiGatePolicy {
    fn default() -> Self {
        Self {
            max_mcnemar_p1: 0.05,
            max_lockbox_mcnemar_p1: 0.05,
            max_rule_kill_rate: 0.25,
            min_baseline_dev_rate: 0.15,
            max_baseline_dev_rate: 0.70,
            min_positive_control_rate: 0.80,
            max_think_truncation_rate: 0.05,
            max_answer_truncation_rate: 0.05,
            min_distinct_output_ratio: 0.90,
            max_oof_gross_losses: 0,
        }
    }
}

/// Pure-Rust minimal arbitrary-precision unsigned integer (base `2^32`, little-endian limbs)
/// used solely for exact binomial tail sums in McNemar's test.
#[derive(Debug, Clone, PartialEq, Eq)]
struct BigUint {
    limbs: Vec<u32>,
}

impl BigUint {
    fn one() -> Self {
        Self { limbs: vec![1] }
    }

    fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    fn normalize(&mut self) {
        while matches!(self.limbs.last(), Some(&0)) {
            self.limbs.pop();
        }
    }

    fn add_assign(&mut self, other: &Self) {
        let max_len = self.limbs.len().max(other.limbs.len());
        self.limbs.resize(max_len, 0);
        let mut carry: u64 = 0;
        for i in 0..max_len {
            let a = u64::from(self.limbs[i]);
            let b = u64::from(other.limbs.get(i).copied().unwrap_or(0));
            let sum = a + b + carry;
            self.limbs[i] = (sum & 0xFFFF_FFFF) as u32;
            carry = sum >> 32;
        }
        if carry > 0 {
            self.limbs.push(carry as u32);
        }
        self.normalize();
    }

    fn mul_u64(&mut self, factor: u64) {
        if self.is_zero() || factor == 0 {
            self.limbs.clear();
            return;
        }
        if factor == 1 {
            return;
        }
        let mut carry: u128 = 0;
        let f = u128::from(factor);
        for limb in &mut self.limbs {
            let prod = u128::from(*limb) * f + carry;
            *limb = (prod & 0xFFFF_FFFF) as u32;
            carry = prod >> 32;
        }
        while carry > 0 {
            self.limbs.push((carry & 0xFFFF_FFFF) as u32);
            carry >>= 32;
        }
        self.normalize();
    }

    fn div_u64_exact(&mut self, divisor: u64) -> Result<(), String> {
        if divisor == 0 {
            return Err("division by zero in exact McNemar binomial calculation".to_string());
        }
        if self.is_zero() || divisor == 1 {
            return Ok(());
        }
        let d = u128::from(divisor);
        let mut rem: u128 = 0;
        for limb in self.limbs.iter_mut().rev() {
            let cur = (rem << 32) | u128::from(*limb);
            let q = cur / d;
            rem = cur % d;
            *limb = q as u32;
        }
        self.normalize();
        if rem != 0 {
            return Err(format!(
                "non-exact binomial division by {divisor} (remainder {rem})"
            ));
        }
        Ok(())
    }

    fn bit_len(&self) -> u64 {
        let Some(&top) = self.limbs.last() else {
            return 0;
        };
        let top_bits = u64::from(32 - top.leading_zeros());
        let lower_limbs = self.limbs.len().saturating_sub(1) as u64;
        lower_limbs.saturating_mul(32).saturating_add(top_bits)
    }

    /// Extract up to the highest 64 significant bits and the bit-shift offset `shift`
    /// such that `self ≈ top_u64 * 2^shift`.
    fn top_u64_and_shift(&self) -> (u64, u64) {
        let bits = self.bit_len();
        if bits == 0 {
            return (0, 0);
        }
        let shift = bits.saturating_sub(64);
        let limb_idx = (shift / 32) as usize;
        let bit_off = (shift % 32) as u32;

        let l0 = u64::from(self.limbs.get(limb_idx).copied().unwrap_or(0));
        let l1 = u64::from(self.limbs.get(limb_idx + 1).copied().unwrap_or(0));
        let l2 = u64::from(self.limbs.get(limb_idx + 2).copied().unwrap_or(0));

        let top = if bit_off == 0 {
            l0 | (l1 << 32)
        } else {
            (l0 >> bit_off) | (l1 << (32 - bit_off)) | (l2 << (64 - bit_off))
        };
        (top, shift)
    }

    /// Compute `self / 2^pow2_exp` accurately as `f64` in `[0.0, 1.0]` without overflow.
    fn to_f64_div_pow2(&self, pow2_exp: u64) -> f64 {
        if self.is_zero() {
            return 0.0;
        }
        let (top, shift) = self.top_u64_and_shift();
        let top_f = top as f64;
        let net_exp_i128 = i128::from(shift) - i128::from(pow2_exp);
        if net_exp_i128 < -1150 {
            return 0.0;
        }
        if net_exp_i128 > 1023 {
            return 1.0;
        }
        let net_exp = net_exp_i128 as i32;
        let scaled = if net_exp < -1022 {
            // Two-step scaling avoids premature subnormal zeroing in powi.
            let first = top_f * 2.0_f64.powi(-1022);
            first * 2.0_f64.powi(net_exp + 1022)
        } else {
            top_f * 2.0_f64.powi(net_exp)
        };
        scaled.clamp(0.0, 1.0)
    }

    fn to_decimal_string(&self) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        const BASE: u64 = 1_000_000_000;
        let mut tmp = self.clone();
        let mut chunks: Vec<u32> = Vec::new();
        while !tmp.is_zero() {
            let mut rem: u64 = 0;
            for limb in tmp.limbs.iter_mut().rev() {
                let cur = (rem << 32) | u64::from(*limb);
                *limb = (cur / BASE) as u32;
                rem = cur % BASE;
            }
            tmp.normalize();
            chunks.push(rem as u32);
        }
        let mut out = String::new();
        if let Some(&most_sig) = chunks.last() {
            out.push_str(&most_sig.to_string());
        }
        for &chunk in chunks.iter().rev().skip(1) {
            out.push_str(&format!("{chunk:09}"));
        }
        out
    }
}

/// Exact integer one-sided paired McNemar binomial test output.
#[derive(Debug, Clone, PartialEq)]
pub struct ExactMcNemarResult {
    pub n10_wins: u64,
    pub n01_losses: u64,
    pub discordant_total: u64,
    pub net_gain: i64,
    pub p_one_sided: f64,
    pub tail_numerator_decimal: String,
    pub denominator_pow2_exp: u64,
}

/// Compute exact one-sided paired McNemar binomial p-value for `H1: n10 > n01`:
/// `P(Binomial(n10 + n01, 0.5) >= n10) = (sum_{k=n10}^{n} C(n, k)) / 2^n`
/// using exact arbitrary-precision integer combinatorics.
pub fn exact_mcnemar_one_sided(
    n10_wins: u64,
    n01_losses: u64,
) -> Result<ExactMcNemarResult, String> {
    let n = n10_wins
        .checked_add(n01_losses)
        .ok_or_else(|| "discordant count overflow in exact_mcnemar_one_sided".to_string())?;
    let net_gain = i128::from(n10_wins) - i128::from(n01_losses);
    let net_gain_i64 = i64::try_from(net_gain)
        .map_err(|_| "net_gain overflow in exact_mcnemar_one_sided".to_string())?;

    if n == 0 {
        return Ok(ExactMcNemarResult {
            n10_wins,
            n01_losses,
            discordant_total: 0,
            net_gain: 0,
            p_one_sided: 1.0,
            tail_numerator_decimal: "1".to_string(),
            denominator_pow2_exp: 0,
        });
    }

    // By symmetry, sum_{k=n10}^{n} C(n, k) == sum_{j=0}^{n01} C(n, j).
    // Iterating j from 0..=n01 is exact and starts from C(n, 0) = 1.
    let mut coeff = BigUint::one();
    let mut tail = BigUint::one();
    for j in 0..n01_losses {
        coeff.mul_u64(n - j);
        coeff.div_u64_exact(j + 1)?;
        tail.add_assign(&coeff);
    }

    let p_one_sided = tail.to_f64_div_pow2(n);
    Ok(ExactMcNemarResult {
        n10_wins,
        n01_losses,
        discordant_total: n,
        net_gain: net_gain_i64,
        p_one_sided,
        tail_numerator_decimal: tail.to_decimal_string(),
        denominator_pow2_exp: n,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct AlphaBudgetAccounting {
    pub existing_campaign_alpha_spent: f64,
    pub wave_alpha_budget: f64,
    pub wave_alpha_spent: f64,
    pub remaining_alpha: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HarnessHealthMetrics {
    pub positive_control_pass_rate: f64,
    pub think_truncation_rate: f64,
    pub answer_truncation_rate: f64,
    pub distinct_output_ratio: f64,
    pub unified_stage_caps_verified: bool,
    pub in_repo_verifier_verified: bool,
    pub exact_redteam_error_codes_verified: bool,
    pub zero_split_overlap_verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevCalibrationMetrics {
    pub rule_kill_passed: u64,
    pub rule_kill_total: u64,
    pub baseline_dev_passed: u64,
    pub baseline_dev_total: u64,
}

impl DevCalibrationMetrics {
    pub fn rule_kill_rate(&self) -> Option<f64> {
        if self.rule_kill_total == 0 {
            None
        } else {
            Some(self.rule_kill_passed as f64 / self.rule_kill_total as f64)
        }
    }

    pub fn baseline_dev_rate(&self) -> Option<f64> {
        if self.baseline_dev_total == 0 {
            None
        } else {
            Some(self.baseline_dev_passed as f64 / self.baseline_dev_total as f64)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OofRetentionMetrics {
    pub passed: u64,
    pub total: u64,
    pub gross_losses: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairedContrastCounts {
    pub n10_wins: u64,
    pub n01_losses: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArmAggregate {
    pub label: String,
    pub checkpoint_sha256: String,
    pub process_pid: Option<u64>,
    pub dev_guard_passed: u64,
    pub dev_guard_total: u64,
    pub eval_confirm_passed: u64,
    pub eval_confirm_total: u64,
    pub oof_36: OofRetentionMetrics,
    pub optimizer_updates: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationArm {
    pub arm: ArmAggregate,
    pub parent_sha256: String,
    pub reloaded_in_fresh_process: bool,
    pub vs_parent_dev_guard: PairedContrastCounts,
    pub vs_g0_eval_confirm: PairedContrastCounts,
    pub vs_parent_eval_confirm: Option<PairedContrastCounts>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlArm {
    pub arm: ArmAggregate,
    pub matched_total_budget_verified: bool,
    pub candidate_vs_control_eval_confirm: PairedContrastCounts,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalLockboxReceipt {
    pub lockbox_id: String,
    pub seed_domain: String,
    pub expected_stripped_empty: bool,
    pub single_use_second_replay_refused: bool,
    pub aggregate_only_verified: bool,
    pub baseline_passed: u64,
    pub candidate_passed: u64,
    pub total: u64,
    pub candidate_vs_baseline: PairedContrastCounts,
    pub environment_lab_passed: bool,
    pub environment_lab_decision: String,
    pub receipt_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignLedgerContext {
    pub prior_campaign_id: String,
    pub prior_campaign_status: String,
    pub prior_latest_decision: String,
    pub no_advance_streak: u64,
    pub no_advance_limit: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedDigest {
    pub rel_path: String,
    pub sha256: String,
}

/// Complete aggregate-only sealed campaign receipt ingested by `gate-rsi-campaign`.
#[derive(Debug, Clone, PartialEq)]
pub struct RsiCampaignInput {
    pub campaign_id: String,
    pub wave_id: String,
    pub regime: String,
    pub scope_qualifier: String,
    pub target_provenance: String,
    pub commit_sha: String,
    pub updated_date: String,
    pub teacher_calls: u64,
    pub alpha_budget: AlphaBudgetAccounting,
    pub harness_health: HarnessHealthMetrics,
    pub dev_calibration: DevCalibrationMetrics,
    pub g0_star: ArmAggregate,
    pub g1: Option<GenerationArm>,
    pub g2: Option<GenerationArm>,
    pub frozen_g0_fork: Option<ControlArm>,
    pub placebo_fork: Option<ControlArm>,
    pub external_lockbox: Option<ExternalLockboxReceipt>,
    pub ledger_status: CampaignLedgerContext,
    pub artifact_digests: Vec<NamedDigest>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EvaluatedContrasts {
    pub g1_vs_g0_dev_guard: Option<ExactMcNemarResult>,
    pub g1_vs_g0_eval_confirm: Option<ExactMcNemarResult>,
    pub g2_vs_g1_dev_guard: Option<ExactMcNemarResult>,
    pub g2_vs_g1_eval_confirm: Option<ExactMcNemarResult>,
    pub g2_vs_g0_eval_confirm: Option<ExactMcNemarResult>,
    pub final_vs_frozen_g0_eval_confirm: Option<ExactMcNemarResult>,
    pub final_vs_placebo_eval_confirm: Option<ExactMcNemarResult>,
    pub external_lockbox_vs_g0: Option<ExactMcNemarResult>,
}

/// Status of each step on the "How Close Are We to Provable RSI?" ladder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LadderStepStatus {
    Done,
    InProgress,
    Failed,
    UpNext,
}

impl LadderStepStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            LadderStepStatus::Done => "done",
            LadderStepStatus::InProgress => "in_progress",
            LadderStepStatus::Failed => "failed",
            LadderStepStatus::UpNext => "up_next",
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            LadderStepStatus::Done => "✅ Done",
            LadderStepStatus::InProgress => "🔄 In Progress",
            LadderStepStatus::Failed => "❌ Failed",
            LadderStepStatus::UpNext => "⬜ Up Next",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RsiLadderState {
    pub pipeline_valid: LadderStepStatus,
    pub gen1_gain: LadderStepStatus,
    pub gen2_compounding: LadderStepStatus,
    pub blind_external_lockbox: LadderStepStatus,
}

/// Complete deterministic output of evaluating an RSI campaign receipt.
#[derive(Debug, Clone, PartialEq)]
pub struct RsiGateVerdict {
    pub schema: String,
    pub campaign_id: String,
    pub wave_id: String,
    pub verdict: RsiVerdict,
    pub pipeline_valid: bool,
    pub alpha_budget_valid: bool,
    pub dev_calibration_valid: bool,
    pub oof_36_zero_loss_verified: bool,
    pub causal_inheritance_verified: bool,
    pub external_lockbox_confirmed: bool,
    pub rule_kill_rate: Option<f64>,
    pub baseline_dev_rate: Option<f64>,
    pub contrasts: EvaluatedContrasts,
    pub ladder: RsiLadderState,
    pub failures: Vec<GateFailure>,
    pub policy: RsiGatePolicy,
}

/// Recursively enforce that an input JSON payload is strictly aggregate-only.
pub fn assert_aggregate_only_json(val: &JsonValue, context: &str) -> Result<(), String> {
    match val {
        JsonValue::Object(map) => {
            for (k, v) in map {
                if FORBIDDEN_NON_AGGREGATE_KEYS.contains(&k.as_str()) {
                    return Err(format!(
                        "aggregate-only firewall rejected forbidden non-aggregate key `{k}` in `{context}`"
                    ));
                }
                assert_aggregate_only_json(v, context)?;
            }
            Ok(())
        }
        JsonValue::Array(items) => {
            for item in items {
                assert_aggregate_only_json(item, context)?;
            }
            Ok(())
        }
        JsonValue::Null
        | JsonValue::Bool(_)
        | JsonValue::Int(_)
        | JsonValue::Float(_)
        | JsonValue::Str(_) => Ok(()),
    }
}

/// Fail-closed publication hygiene check: zero host-local paths and zero forbidden trajectory tokens.
pub fn assert_publication_hygiene(text: &str, context: &str) -> Result<(), String> {
    assert_no_host_paths(text, context)?;
    if text.contains("C:\\Users\\") {
        return Err(format!(
            "host-local Windows path prefix `C:\\Users\\` detected in `{context}`"
        ));
    }
    for forbidden_marker in [
        "\"raw_token_ids\"",
        "\"generated_code\"",
        "\"hidden_vectors\"",
        "\"eval_rows\"",
        "\"sealed_answers\"",
    ] {
        if text.contains(forbidden_marker) {
            return Err(format!(
                "forbidden non-aggregate trajectory key `{forbidden_marker}` detected in `{context}`"
            ));
        }
    }
    Ok(())
}

pub fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn push_failure(failures: &mut Vec<GateFailure>, code: GateFailureCode, detail: impl Into<String>) {
    failures.push(GateFailure {
        code,
        severity: code.severity(),
        detail: detail.into(),
    });
}

/// Evaluate all statistical-governance, calibration, retention, causal-inheritance, and lockbox gates.
pub fn evaluate_rsi_campaign(
    input: &RsiCampaignInput,
    policy: &RsiGatePolicy,
) -> Result<RsiGateVerdict, String> {
    let mut failures: Vec<GateFailure> = Vec::new();

    // 1. Autonomous provenance & alpha-budget accounting
    if input.teacher_calls != 0 {
        push_failure(
            &mut failures,
            GateFailureCode::TeacherCallsNonZero,
            format!(
                "teacher_calls must be 0 for autonomous RSI; observed {}",
                input.teacher_calls
            ),
        );
    }

    let mut alpha_budget_valid = true;
    let ab = &input.alpha_budget;
    if !ab.existing_campaign_alpha_spent.is_finite() || ab.existing_campaign_alpha_spent != 0.0 {
        alpha_budget_valid = false;
        push_failure(
            &mut failures,
            GateFailureCode::ExistingCampaignAlphaSpent,
            format!(
                "existing_campaign_alpha_spent must be exactly 0.0; observed {}",
                ab.existing_campaign_alpha_spent
            ),
        );
    }
    let expected_rem = ab.wave_alpha_budget - ab.wave_alpha_spent;
    if !ab.wave_alpha_budget.is_finite()
        || !ab.wave_alpha_spent.is_finite()
        || !ab.remaining_alpha.is_finite()
        || ab.wave_alpha_budget <= 0.0
        || ab.wave_alpha_budget > 1.0
        || ab.wave_alpha_spent < 0.0
        || ab.wave_alpha_spent > ab.wave_alpha_budget
        || ab.remaining_alpha < -1e-12
        || (ab.remaining_alpha - expected_rem).abs() > 1e-6
    {
        alpha_budget_valid = false;
        push_failure(
            &mut failures,
            GateFailureCode::WaveAlphaBudgetInvalid,
            format!(
                "invalid wave alpha accounting: budget={} spent={} remaining={}",
                ab.wave_alpha_budget, ab.wave_alpha_spent, ab.remaining_alpha
            ),
        );
    }

    // 2. Harness health (AGENTS.md §7.2 G0 smoke & instrument invariants)
    let hh = &input.harness_health;
    if !hh.positive_control_pass_rate.is_finite()
        || hh.positive_control_pass_rate < policy.min_positive_control_rate
    {
        push_failure(
            &mut failures,
            GateFailureCode::PositiveControlFailed,
            format!(
                "positive_control_pass_rate {:.4} < {:.4}",
                hh.positive_control_pass_rate, policy.min_positive_control_rate
            ),
        );
    }
    if !hh.think_truncation_rate.is_finite()
        || hh.think_truncation_rate > policy.max_think_truncation_rate
    {
        push_failure(
            &mut failures,
            GateFailureCode::ThinkTruncationExceeded,
            format!(
                "think_truncation_rate {:.4} > {:.4}",
                hh.think_truncation_rate, policy.max_think_truncation_rate
            ),
        );
    }
    if !hh.answer_truncation_rate.is_finite()
        || hh.answer_truncation_rate > policy.max_answer_truncation_rate
    {
        push_failure(
            &mut failures,
            GateFailureCode::AnswerTruncationExceeded,
            format!(
                "answer_truncation_rate {:.4} > {:.4}",
                hh.answer_truncation_rate, policy.max_answer_truncation_rate
            ),
        );
    }
    if !hh.distinct_output_ratio.is_finite()
        || hh.distinct_output_ratio < policy.min_distinct_output_ratio
    {
        push_failure(
            &mut failures,
            GateFailureCode::OutputDistinctnessTooLow,
            format!(
                "distinct_output_ratio {:.4} < {:.4}",
                hh.distinct_output_ratio, policy.min_distinct_output_ratio
            ),
        );
    }
    if !hh.unified_stage_caps_verified {
        push_failure(
            &mut failures,
            GateFailureCode::StageCapDivergence,
            "unified_stage_caps_verified is false",
        );
    }
    if !hh.in_repo_verifier_verified {
        push_failure(
            &mut failures,
            GateFailureCode::VerifierNotInRepo,
            "in_repo_verifier_verified is false",
        );
    }
    if !hh.exact_redteam_error_codes_verified {
        push_failure(
            &mut failures,
            GateFailureCode::RedteamErrorCodesNotExact,
            "exact_redteam_error_codes_verified is false",
        );
    }
    if !hh.zero_split_overlap_verified {
        push_failure(
            &mut failures,
            GateFailureCode::SplitOverlapDetected,
            "zero_split_overlap_verified is false (0% DEV/VAL/lockbox overlap required)",
        );
    }

    // 3. DEV rule-kill (<= 25%) & baseline difficulty band (15%–70%)
    let mut dev_calibration_valid = true;
    let rule_kill_rate = input.dev_calibration.rule_kill_rate();
    match rule_kill_rate {
        None => {
            dev_calibration_valid = false;
            push_failure(
                &mut failures,
                GateFailureCode::RuleKillExceeded,
                "rule_kill_total must be > 0",
            );
        }
        Some(rate) if rate > policy.max_rule_kill_rate => {
            dev_calibration_valid = false;
            push_failure(
                &mut failures,
                GateFailureCode::RuleKillExceeded,
                format!(
                    "rule-kill solve rate {:.2}% ({}/{}) exceeds {:.2}% ceiling",
                    rate * 100.0,
                    input.dev_calibration.rule_kill_passed,
                    input.dev_calibration.rule_kill_total,
                    policy.max_rule_kill_rate * 100.0
                ),
            );
        }
        Some(_) => {}
    }

    let baseline_dev_rate = input.dev_calibration.baseline_dev_rate();
    match baseline_dev_rate {
        None => {
            dev_calibration_valid = false;
            push_failure(
                &mut failures,
                GateFailureCode::BaselineBandOutOfRange,
                "baseline_dev_total must be > 0",
            );
        }
        Some(rate)
            if rate < policy.min_baseline_dev_rate || rate > policy.max_baseline_dev_rate =>
        {
            dev_calibration_valid = false;
            push_failure(
                &mut failures,
                GateFailureCode::BaselineBandOutOfRange,
                format!(
                    "baseline DEV solve rate {:.2}% ({}/{}) outside required [{:.0}%, {:.0}%] band",
                    rate * 100.0,
                    input.dev_calibration.baseline_dev_passed,
                    input.dev_calibration.baseline_dev_total,
                    policy.min_baseline_dev_rate * 100.0,
                    policy.max_baseline_dev_rate * 100.0
                ),
            );
        }
        Some(_) => {}
    }

    if !is_valid_sha256_hex(&input.g0_star.checkpoint_sha256) {
        push_failure(
            &mut failures,
            GateFailureCode::InvalidCheckpointDigest,
            "g0_star.checkpoint_sha256 must be a 64-character lowercase hex SHA-256 digest",
        );
    }

    // 4. Compute exact McNemar contrasts for all supplied arms
    let g1_vs_g0_dev_guard = match &input.g1 {
        Some(g1) => Some(exact_mcnemar_one_sided(
            g1.vs_parent_dev_guard.n10_wins,
            g1.vs_parent_dev_guard.n01_losses,
        )?),
        None => None,
    };
    let g1_vs_g0_eval_confirm = match &input.g1 {
        Some(g1) => Some(exact_mcnemar_one_sided(
            g1.vs_g0_eval_confirm.n10_wins,
            g1.vs_g0_eval_confirm.n01_losses,
        )?),
        None => None,
    };
    let g2_vs_g1_dev_guard = match &input.g2 {
        Some(g2) => Some(exact_mcnemar_one_sided(
            g2.vs_parent_dev_guard.n10_wins,
            g2.vs_parent_dev_guard.n01_losses,
        )?),
        None => None,
    };
    let g2_vs_g1_eval_confirm = match &input.g2 {
        Some(g2) => match g2.vs_parent_eval_confirm {
            Some(c) => Some(exact_mcnemar_one_sided(c.n10_wins, c.n01_losses)?),
            None => None,
        },
        None => None,
    };
    let g2_vs_g0_eval_confirm = match &input.g2 {
        Some(g2) => Some(exact_mcnemar_one_sided(
            g2.vs_g0_eval_confirm.n10_wins,
            g2.vs_g0_eval_confirm.n01_losses,
        )?),
        None => None,
    };
    let final_vs_frozen_g0_eval_confirm = match &input.frozen_g0_fork {
        Some(fr) => Some(exact_mcnemar_one_sided(
            fr.candidate_vs_control_eval_confirm.n10_wins,
            fr.candidate_vs_control_eval_confirm.n01_losses,
        )?),
        None => None,
    };
    let final_vs_placebo_eval_confirm = match &input.placebo_fork {
        Some(pl) => Some(exact_mcnemar_one_sided(
            pl.candidate_vs_control_eval_confirm.n10_wins,
            pl.candidate_vs_control_eval_confirm.n01_losses,
        )?),
        None => None,
    };
    let external_lockbox_vs_g0 = match &input.external_lockbox {
        Some(lb) => Some(exact_mcnemar_one_sided(
            lb.candidate_vs_baseline.n10_wins,
            lb.candidate_vs_baseline.n01_losses,
        )?),
        None => None,
    };

    // 5. OOF_36 0-loss retention & G1 / G2 lineage / compounding gates
    let mut oof_36_zero_loss_verified = input.g0_star.oof_36.total > 0
        && input.g0_star.oof_36.gross_losses <= policy.max_oof_gross_losses;
    if !oof_36_zero_loss_verified {
        push_failure(
            &mut failures,
            GateFailureCode::Oof36RetentionRegression,
            format!(
                "G0* OOF_36 baseline invalid: passed={}/{} gross_losses={}",
                input.g0_star.oof_36.passed,
                input.g0_star.oof_36.total,
                input.g0_star.oof_36.gross_losses
            ),
        );
    }

    let mut g1_passed = false;
    match &input.g1 {
        None => {
            push_failure(
                &mut failures,
                GateFailureCode::MissingG1Generation,
                "G1 generation receipt is absent",
            );
        }
        Some(g1) => {
            let mut ok = true;
            if !is_valid_sha256_hex(&g1.arm.checkpoint_sha256) {
                ok = false;
                push_failure(
                    &mut failures,
                    GateFailureCode::InvalidCheckpointDigest,
                    "g1.arm.checkpoint_sha256 is not a valid 64-char hex SHA-256",
                );
            }
            if g1.arm.checkpoint_sha256 == input.g0_star.checkpoint_sha256 {
                ok = false;
                push_failure(
                    &mut failures,
                    GateFailureCode::CheckpointHashNotMutated,
                    "G1 checkpoint SHA-256 is identical to G0* baseline",
                );
            }
            if g1.parent_sha256 != input.g0_star.checkpoint_sha256 {
                ok = false;
                push_failure(
                    &mut failures,
                    GateFailureCode::ParentLineageMismatch,
                    "G1 parent_sha256 does not match G0* checkpoint_sha256",
                );
            }
            if !g1.reloaded_in_fresh_process {
                ok = false;
                push_failure(
                    &mut failures,
                    GateFailureCode::FreshProcessReloadMissing,
                    "G1 was not reloaded in a fresh process before evaluation",
                );
            }
            if g1.arm.oof_36.total == 0 || g1.arm.oof_36.gross_losses > policy.max_oof_gross_losses
            {
                ok = false;
                oof_36_zero_loss_verified = false;
                push_failure(
                    &mut failures,
                    GateFailureCode::Oof36RetentionRegression,
                    format!(
                        "G1 OOF_36 retention regression: {}/{} with {} gross losses (max {})",
                        g1.arm.oof_36.passed,
                        g1.arm.oof_36.total,
                        g1.arm.oof_36.gross_losses,
                        policy.max_oof_gross_losses
                    ),
                );
            }
            if let Some(ref c) = g1_vs_g0_eval_confirm {
                if c.net_gain <= 0 || c.p_one_sided > policy.max_mcnemar_p1 {
                    ok = false;
                    push_failure(
                        &mut failures,
                        GateFailureCode::G1VsG0NotSignificant,
                        format!(
                            "G1 vs G0* EVAL_CONFIRM failed significance: net={:+}, {}W:{}L, exact p1={:.6} (max {:.4})",
                            c.net_gain, c.n10_wins, c.n01_losses, c.p_one_sided, policy.max_mcnemar_p1
                        ),
                    );
                }
            }
            g1_passed = ok;
        }
    }

    let mut g2_passed = false;
    match (&input.g1, &input.g2) {
        (_, None) => {
            push_failure(
                &mut failures,
                GateFailureCode::MissingG2Generation,
                "G2 generation receipt is absent (multi-generation compounding requires G0* -> G1 -> G2)",
            );
        }
        (g1_opt, Some(g2)) => {
            let mut ok = true;
            if !is_valid_sha256_hex(&g2.arm.checkpoint_sha256) {
                ok = false;
                push_failure(
                    &mut failures,
                    GateFailureCode::InvalidCheckpointDigest,
                    "g2.arm.checkpoint_sha256 is not a valid 64-char hex SHA-256",
                );
            }
            if let Some(g1) = g1_opt {
                if g2.arm.checkpoint_sha256 == g1.arm.checkpoint_sha256 {
                    ok = false;
                    push_failure(
                        &mut failures,
                        GateFailureCode::CheckpointHashNotMutated,
                        "G2 checkpoint SHA-256 is identical to G1 parent",
                    );
                }
                if g2.parent_sha256 != g1.arm.checkpoint_sha256 {
                    ok = false;
                    push_failure(
                        &mut failures,
                        GateFailureCode::ParentLineageMismatch,
                        "G2 parent_sha256 does not match G1 checkpoint_sha256",
                    );
                }
            }
            if !g2.reloaded_in_fresh_process {
                ok = false;
                push_failure(
                    &mut failures,
                    GateFailureCode::FreshProcessReloadMissing,
                    "G2 was not reloaded in a fresh process before evaluation",
                );
            }
            if g2.arm.oof_36.total == 0 || g2.arm.oof_36.gross_losses > policy.max_oof_gross_losses
            {
                ok = false;
                oof_36_zero_loss_verified = false;
                push_failure(
                    &mut failures,
                    GateFailureCode::Oof36RetentionRegression,
                    format!(
                        "G2 OOF_36 retention regression: {}/{} with {} gross losses (max {})",
                        g2.arm.oof_36.passed,
                        g2.arm.oof_36.total,
                        g2.arm.oof_36.gross_losses,
                        policy.max_oof_gross_losses
                    ),
                );
            }
            if let Some(ref c_g0) = g2_vs_g0_eval_confirm {
                if c_g0.net_gain <= 0 || c_g0.p_one_sided > policy.max_mcnemar_p1 {
                    ok = false;
                    push_failure(
                        &mut failures,
                        GateFailureCode::G2CompoundingNotProven,
                        format!(
                            "G2 vs G0* EVAL_CONFIRM failed significance: net={:+}, {}W:{}L, exact p1={:.6} (max {:.4})",
                            c_g0.net_gain,
                            c_g0.n10_wins,
                            c_g0.n01_losses,
                            c_g0.p_one_sided,
                            policy.max_mcnemar_p1
                        ),
                    );
                }
            }
            let step_g2_vs_g1 = g2_vs_g1_eval_confirm
                .as_ref()
                .or(g2_vs_g1_dev_guard.as_ref());
            if let Some(c_g1) = step_g2_vs_g1 {
                if c_g1.net_gain <= 0 {
                    ok = false;
                    push_failure(
                        &mut failures,
                        GateFailureCode::G2CompoundingNotProven,
                        format!(
                            "G2 did not strictly improve over G1: net={:+}, {}W:{}L",
                            c_g1.net_gain, c_g1.n10_wins, c_g1.n01_losses
                        ),
                    );
                }
            }
            g2_passed = ok;
        }
    }

    // 6. Causal-inheritance controls: frozen_G0_fork (matched total budget) & placebo_fork
    let mut frozen_ok = false;
    match &input.frozen_g0_fork {
        None => {
            push_failure(
                &mut failures,
                GateFailureCode::MissingFrozenG0Control,
                "matched-budget frozen_G0_fork control receipt is absent",
            );
        }
        Some(fr) => {
            let mut ok = true;
            if !fr.matched_total_budget_verified {
                ok = false;
                push_failure(
                    &mut failures,
                    GateFailureCode::FrozenG0BudgetUnmatched,
                    "frozen_G0_fork matched_total_budget_verified is false",
                );
            }
            if let Some(ref c) = final_vs_frozen_g0_eval_confirm {
                if c.net_gain <= 0 || c.p_one_sided > policy.max_mcnemar_p1 {
                    ok = false;
                    push_failure(
                        &mut failures,
                        GateFailureCode::CausalInheritanceOverFrozenG0Failed,
                        format!(
                            "candidate vs frozen_G0_fork failed causal-inheritance bar: net={:+}, {}W:{}L, exact p1={:.6} (max {:.4})",
                            c.net_gain, c.n10_wins, c.n01_losses, c.p_one_sided, policy.max_mcnemar_p1
                        ),
                    );
                }
            }
            frozen_ok = ok;
        }
    }

    let mut placebo_ok = false;
    match &input.placebo_fork {
        None => {
            push_failure(
                &mut failures,
                GateFailureCode::MissingPlaceboControl,
                "shuffled/placebo control receipt is absent",
            );
        }
        Some(_) => {
            let mut ok = true;
            if let Some(ref c) = final_vs_placebo_eval_confirm {
                if c.net_gain <= 0 || c.p_one_sided > policy.max_mcnemar_p1 {
                    ok = false;
                    push_failure(
                        &mut failures,
                        GateFailureCode::PlaceboControlNotBeaten,
                        format!(
                            "candidate vs placebo_fork failed control bar: net={:+}, {}W:{}L, exact p1={:.6} (max {:.4})",
                            c.net_gain, c.n10_wins, c.n01_losses, c.p_one_sided, policy.max_mcnemar_p1
                        ),
                    );
                }
            }
            placebo_ok = ok;
        }
    }

    // 7. Blind single-use external lockbox gate (`environment-lab`)
    let mut external_lockbox_confirmed = false;
    if let Some(lb) = &input.external_lockbox {
        let mut lb_ok = true;
        if !lb.expected_stripped_empty {
            lb_ok = false;
            push_failure(
                &mut failures,
                GateFailureCode::LockboxExpectedNotStripped,
                format!(
                    "external lockbox `{}` did not verify stripped expected == {{}}",
                    lb.lockbox_id
                ),
            );
        }
        if !lb.aggregate_only_verified {
            lb_ok = false;
            push_failure(
                &mut failures,
                GateFailureCode::LockboxAggregateOnlyUnverified,
                format!(
                    "external lockbox `{}` aggregate_only_verified is false",
                    lb.lockbox_id
                ),
            );
        }
        if !lb.single_use_second_replay_refused {
            lb_ok = false;
            push_failure(
                &mut failures,
                GateFailureCode::LockboxReplayRefusalUnverified,
                format!(
                    "external lockbox `{}` did not prove single-use 2nd replay refusal",
                    lb.lockbox_id
                ),
            );
        }
        if !lb.environment_lab_passed {
            lb_ok = false;
            push_failure(
                &mut failures,
                GateFailureCode::LockboxNotPassed,
                format!(
                    "external lockbox `{}` returned environment_lab_passed=false (decision={})",
                    lb.lockbox_id, lb.environment_lab_decision
                ),
            );
        }
        if let Some(ref c) = external_lockbox_vs_g0 {
            if c.net_gain <= 0 || c.p_one_sided > policy.max_lockbox_mcnemar_p1 {
                lb_ok = false;
                push_failure(
                    &mut failures,
                    GateFailureCode::LockboxMcNemarNotSignificant,
                    format!(
                        "external lockbox `{}` McNemar contrast failed: net={:+}, {}W:{}L, exact p1={:.6} (max {:.4})",
                        lb.lockbox_id,
                        c.net_gain,
                        c.n10_wins,
                        c.n01_losses,
                        c.p_one_sided,
                        policy.max_lockbox_mcnemar_p1
                    ),
                );
            }
        }
        external_lockbox_confirmed = lb_ok;
    }

    // 8. Final exhaustive verdict synthesis
    let has_void_defect = failures
        .iter()
        .any(|f| f.severity == FailureSeverity::VoidHarness);
    let pipeline_valid = !has_void_defect;
    let causal_inheritance_verified = pipeline_valid
        && g1_passed
        && g2_passed
        && frozen_ok
        && placebo_ok
        && oof_36_zero_loss_verified;

    let verdict = if has_void_defect {
        RsiVerdict::VoidHarnessDefect
    } else if !causal_inheritance_verified {
        RsiVerdict::HoldStayDev
    } else if input.external_lockbox.is_none() {
        RsiVerdict::ReadyForExternalLockbox
    } else if external_lockbox_confirmed {
        RsiVerdict::WeightRsiConfirmed
    } else {
        RsiVerdict::HoldStayDev
    };

    let ladder = RsiLadderState {
        pipeline_valid: if pipeline_valid {
            LadderStepStatus::Done
        } else {
            LadderStepStatus::Failed
        },
        gen1_gain: if !pipeline_valid {
            LadderStepStatus::Failed
        } else if g1_passed {
            LadderStepStatus::Done
        } else if input.g1.is_some() {
            LadderStepStatus::InProgress
        } else {
            LadderStepStatus::UpNext
        },
        gen2_compounding: if !pipeline_valid {
            LadderStepStatus::Failed
        } else if g2_passed && frozen_ok && placebo_ok {
            LadderStepStatus::Done
        } else if input.g2.is_some() || input.frozen_g0_fork.is_some() {
            LadderStepStatus::InProgress
        } else {
            LadderStepStatus::UpNext
        },
        blind_external_lockbox: match verdict {
            RsiVerdict::WeightRsiConfirmed => LadderStepStatus::Done,
            RsiVerdict::ReadyForExternalLockbox => LadderStepStatus::UpNext,
            RsiVerdict::HoldStayDev => {
                if input.external_lockbox.is_some() {
                    LadderStepStatus::Failed
                } else {
                    LadderStepStatus::UpNext
                }
            }
            RsiVerdict::VoidHarnessDefect => LadderStepStatus::Failed,
        },
    };

    Ok(RsiGateVerdict {
        schema: RSI_GATE_SCHEMA.to_string(),
        campaign_id: input.campaign_id.clone(),
        wave_id: input.wave_id.clone(),
        verdict,
        pipeline_valid,
        alpha_budget_valid,
        dev_calibration_valid,
        oof_36_zero_loss_verified,
        causal_inheritance_verified,
        external_lockbox_confirmed: matches!(verdict, RsiVerdict::WeightRsiConfirmed),
        rule_kill_rate,
        baseline_dev_rate,
        contrasts: EvaluatedContrasts {
            g1_vs_g0_dev_guard,
            g1_vs_g0_eval_confirm,
            g2_vs_g1_dev_guard,
            g2_vs_g1_eval_confirm,
            g2_vs_g0_eval_confirm,
            final_vs_frozen_g0_eval_confirm,
            final_vs_placebo_eval_confirm,
            external_lockbox_vs_g0,
        },
        ladder,
        failures,
        policy: policy.clone(),
    })
}

// ---------------------------------------------------------------------------
// JSON deserialization (strict aggregate-only, zero panics)
// ---------------------------------------------------------------------------

fn req_obj<'a>(
    obj: &'a BTreeMap<String, JsonValue>,
    key: &str,
    ctx: &str,
) -> Result<&'a BTreeMap<String, JsonValue>, String> {
    obj.get(key)
        .and_then(JsonValue::as_object)
        .ok_or_else(|| format!("missing or non-object field `{ctx}.{key}`"))
}

fn req_str(obj: &BTreeMap<String, JsonValue>, key: &str, ctx: &str) -> Result<String, String> {
    obj.get(key)
        .and_then(JsonValue::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("missing or non-string field `{ctx}.{key}`"))
}

fn opt_str(obj: &BTreeMap<String, JsonValue>, key: &str) -> Option<String> {
    obj.get(key).and_then(JsonValue::as_str).map(str::to_string)
}

fn req_bool(obj: &BTreeMap<String, JsonValue>, key: &str, ctx: &str) -> Result<bool, String> {
    obj.get(key)
        .and_then(JsonValue::as_bool)
        .ok_or_else(|| format!("missing or non-bool field `{ctx}.{key}`"))
}

fn req_u64(obj: &BTreeMap<String, JsonValue>, key: &str, ctx: &str) -> Result<u64, String> {
    let raw = obj
        .get(key)
        .and_then(JsonValue::as_i64)
        .ok_or_else(|| format!("missing or non-integer field `{ctx}.{key}`"))?;
    u64::try_from(raw).map_err(|_| format!("negative integer {raw} not allowed for `{ctx}.{key}`"))
}

fn opt_u64(obj: &BTreeMap<String, JsonValue>, key: &str, ctx: &str) -> Result<Option<u64>, String> {
    match obj.get(key) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => {
            let raw = v
                .as_i64()
                .ok_or_else(|| format!("non-integer field `{ctx}.{key}`"))?;
            u64::try_from(raw)
                .map(Some)
                .map_err(|_| format!("negative integer {raw} not allowed for `{ctx}.{key}`"))
        }
    }
}

fn req_f64(obj: &BTreeMap<String, JsonValue>, key: &str, ctx: &str) -> Result<f64, String> {
    let v = obj
        .get(key)
        .and_then(JsonValue::as_f64)
        .ok_or_else(|| format!("missing or non-numeric field `{ctx}.{key}`"))?;
    if !v.is_finite() {
        return Err(format!("non-finite float in `{ctx}.{key}`"));
    }
    Ok(v)
}

fn parse_contrast(
    obj: &BTreeMap<String, JsonValue>,
    ctx: &str,
) -> Result<PairedContrastCounts, String> {
    Ok(PairedContrastCounts {
        n10_wins: req_u64(obj, "n10_wins", ctx)?,
        n01_losses: req_u64(obj, "n01_losses", ctx)?,
    })
}

fn parse_oof(obj: &BTreeMap<String, JsonValue>, ctx: &str) -> Result<OofRetentionMetrics, String> {
    Ok(OofRetentionMetrics {
        passed: req_u64(obj, "passed", ctx)?,
        total: req_u64(obj, "total", ctx)?,
        gross_losses: req_u64(obj, "gross_losses", ctx)?,
    })
}

fn parse_arm(obj: &BTreeMap<String, JsonValue>, ctx: &str) -> Result<ArmAggregate, String> {
    let oof_obj = req_obj(obj, "oof_36", ctx)?;
    Ok(ArmAggregate {
        label: req_str(obj, "label", ctx)?,
        checkpoint_sha256: req_str(obj, "checkpoint_sha256", ctx)?,
        process_pid: opt_u64(obj, "process_pid", ctx)?,
        dev_guard_passed: req_u64(obj, "dev_guard_passed", ctx)?,
        dev_guard_total: req_u64(obj, "dev_guard_total", ctx)?,
        eval_confirm_passed: req_u64(obj, "eval_confirm_passed", ctx)?,
        eval_confirm_total: req_u64(obj, "eval_confirm_total", ctx)?,
        oof_36: parse_oof(oof_obj, &format!("{ctx}.oof_36"))?,
        optimizer_updates: opt_u64(obj, "optimizer_updates", ctx)?.unwrap_or(0),
    })
}

fn parse_generation(obj: &BTreeMap<String, JsonValue>, ctx: &str) -> Result<GenerationArm, String> {
    let arm_obj = req_obj(obj, "arm", ctx)?;
    let vs_parent_dev = req_obj(obj, "vs_parent_dev_guard", ctx)?;
    let vs_g0_eval = req_obj(obj, "vs_g0_eval_confirm", ctx)?;
    let vs_parent_eval = match obj.get("vs_parent_eval_confirm") {
        None | Some(JsonValue::Null) => None,
        Some(v) => {
            let m = v
                .as_object()
                .ok_or_else(|| format!("non-object field `{ctx}.vs_parent_eval_confirm`"))?;
            Some(parse_contrast(m, &format!("{ctx}.vs_parent_eval_confirm"))?)
        }
    };
    Ok(GenerationArm {
        arm: parse_arm(arm_obj, &format!("{ctx}.arm"))?,
        parent_sha256: req_str(obj, "parent_sha256", ctx)?,
        reloaded_in_fresh_process: req_bool(obj, "reloaded_in_fresh_process", ctx)?,
        vs_parent_dev_guard: parse_contrast(vs_parent_dev, &format!("{ctx}.vs_parent_dev_guard"))?,
        vs_g0_eval_confirm: parse_contrast(vs_g0_eval, &format!("{ctx}.vs_g0_eval_confirm"))?,
        vs_parent_eval_confirm: vs_parent_eval,
    })
}

fn parse_control(obj: &BTreeMap<String, JsonValue>, ctx: &str) -> Result<ControlArm, String> {
    let arm_obj = req_obj(obj, "arm", ctx)?;
    let contrast_obj = req_obj(obj, "candidate_vs_control_eval_confirm", ctx)?;
    Ok(ControlArm {
        arm: parse_arm(arm_obj, &format!("{ctx}.arm"))?,
        matched_total_budget_verified: req_bool(obj, "matched_total_budget_verified", ctx)?,
        candidate_vs_control_eval_confirm: parse_contrast(
            contrast_obj,
            &format!("{ctx}.candidate_vs_control_eval_confirm"),
        )?,
    })
}

fn parse_lockbox(
    obj: &BTreeMap<String, JsonValue>,
    ctx: &str,
) -> Result<ExternalLockboxReceipt, String> {
    let contrast_obj = req_obj(obj, "candidate_vs_baseline", ctx)?;
    Ok(ExternalLockboxReceipt {
        lockbox_id: req_str(obj, "lockbox_id", ctx)?,
        seed_domain: req_str(obj, "seed_domain", ctx)?,
        expected_stripped_empty: req_bool(obj, "expected_stripped_empty", ctx)?,
        single_use_second_replay_refused: req_bool(obj, "single_use_second_replay_refused", ctx)?,
        aggregate_only_verified: req_bool(obj, "aggregate_only_verified", ctx)?,
        baseline_passed: req_u64(obj, "baseline_passed", ctx)?,
        candidate_passed: req_u64(obj, "candidate_passed", ctx)?,
        total: req_u64(obj, "total", ctx)?,
        candidate_vs_baseline: parse_contrast(
            contrast_obj,
            &format!("{ctx}.candidate_vs_baseline"),
        )?,
        environment_lab_passed: req_bool(obj, "environment_lab_passed", ctx)?,
        environment_lab_decision: req_str(obj, "environment_lab_decision", ctx)?,
        receipt_sha256: opt_str(obj, "receipt_sha256"),
    })
}

/// Parse and firewall-check an aggregate-only RSI campaign receipt JSON string.
pub fn parse_rsi_campaign_json(json_str: &str) -> Result<RsiCampaignInput, String> {
    let parsed = parse_json(json_str).map_err(|e| format!("invalid campaign receipt JSON: {e}"))?;
    assert_aggregate_only_json(&parsed, "campaign_receipt")?;
    let root = parsed
        .as_object()
        .ok_or_else(|| "campaign receipt root must be a JSON object".to_string())?;

    let ab_obj = req_obj(root, "alpha_budget", "root")?;
    let hh_obj = req_obj(root, "harness_health", "root")?;
    let dc_obj = req_obj(root, "dev_calibration", "root")?;
    let g0_obj = req_obj(root, "g0_star", "root")?;
    let ledger_obj = req_obj(root, "ledger_status", "root")?;

    let g1 = match root.get("g1") {
        None | Some(JsonValue::Null) => None,
        Some(v) => Some(parse_generation(
            v.as_object()
                .ok_or_else(|| "field `root.g1` must be object or null".to_string())?,
            "root.g1",
        )?),
    };
    let g2 = match root.get("g2") {
        None | Some(JsonValue::Null) => None,
        Some(v) => Some(parse_generation(
            v.as_object()
                .ok_or_else(|| "field `root.g2` must be object or null".to_string())?,
            "root.g2",
        )?),
    };
    let frozen_g0_fork = match root.get("frozen_g0_fork") {
        None | Some(JsonValue::Null) => None,
        Some(v) => Some(parse_control(
            v.as_object()
                .ok_or_else(|| "field `root.frozen_g0_fork` must be object or null".to_string())?,
            "root.frozen_g0_fork",
        )?),
    };
    let placebo_fork = match root.get("placebo_fork") {
        None | Some(JsonValue::Null) => None,
        Some(v) => Some(parse_control(
            v.as_object()
                .ok_or_else(|| "field `root.placebo_fork` must be object or null".to_string())?,
            "root.placebo_fork",
        )?),
    };
    let external_lockbox = match root.get("external_lockbox") {
        None | Some(JsonValue::Null) => None,
        Some(v) => Some(parse_lockbox(
            v.as_object().ok_or_else(|| {
                "field `root.external_lockbox` must be object or null".to_string()
            })?,
            "root.external_lockbox",
        )?),
    };

    let mut artifact_digests = Vec::new();
    if let Some(arr_val) = root.get("artifact_digests") {
        let arr = arr_val
            .as_array()
            .ok_or_else(|| "field `root.artifact_digests` must be an array".to_string())?;
        for (idx, item) in arr.iter().enumerate() {
            let m = item
                .as_object()
                .ok_or_else(|| format!("artifact_digests[{idx}] must be an object"))?;
            let rel_path = req_str(m, "rel_path", &format!("artifact_digests[{idx}]"))?;
            assert_no_host_paths(&rel_path, &format!("artifact_digests[{idx}].rel_path"))?;
            artifact_digests.push(NamedDigest {
                rel_path,
                sha256: req_str(m, "sha256", &format!("artifact_digests[{idx}]"))?,
            });
        }
    }

    Ok(RsiCampaignInput {
        campaign_id: req_str(root, "campaign_id", "root")?,
        wave_id: req_str(root, "wave_id", "root")?,
        regime: req_str(root, "regime", "root")?,
        scope_qualifier: req_str(root, "scope_qualifier", "root")?,
        target_provenance: req_str(root, "target_provenance", "root")?,
        commit_sha: req_str(root, "commit_sha", "root")?,
        updated_date: req_str(root, "updated_date", "root")?,
        teacher_calls: req_u64(root, "teacher_calls", "root")?,
        alpha_budget: AlphaBudgetAccounting {
            existing_campaign_alpha_spent: req_f64(
                ab_obj,
                "existing_campaign_alpha_spent",
                "root.alpha_budget",
            )?,
            wave_alpha_budget: req_f64(ab_obj, "wave_alpha_budget", "root.alpha_budget")?,
            wave_alpha_spent: req_f64(ab_obj, "wave_alpha_spent", "root.alpha_budget")?,
            remaining_alpha: req_f64(ab_obj, "remaining_alpha", "root.alpha_budget")?,
        },
        harness_health: HarnessHealthMetrics {
            positive_control_pass_rate: req_f64(
                hh_obj,
                "positive_control_pass_rate",
                "root.harness_health",
            )?,
            think_truncation_rate: req_f64(hh_obj, "think_truncation_rate", "root.harness_health")?,
            answer_truncation_rate: req_f64(
                hh_obj,
                "answer_truncation_rate",
                "root.harness_health",
            )?,
            distinct_output_ratio: req_f64(hh_obj, "distinct_output_ratio", "root.harness_health")?,
            unified_stage_caps_verified: req_bool(
                hh_obj,
                "unified_stage_caps_verified",
                "root.harness_health",
            )?,
            in_repo_verifier_verified: req_bool(
                hh_obj,
                "in_repo_verifier_verified",
                "root.harness_health",
            )?,
            exact_redteam_error_codes_verified: req_bool(
                hh_obj,
                "exact_redteam_error_codes_verified",
                "root.harness_health",
            )?,
            zero_split_overlap_verified: req_bool(
                hh_obj,
                "zero_split_overlap_verified",
                "root.harness_health",
            )?,
        },
        dev_calibration: DevCalibrationMetrics {
            rule_kill_passed: req_u64(dc_obj, "rule_kill_passed", "root.dev_calibration")?,
            rule_kill_total: req_u64(dc_obj, "rule_kill_total", "root.dev_calibration")?,
            baseline_dev_passed: req_u64(dc_obj, "baseline_dev_passed", "root.dev_calibration")?,
            baseline_dev_total: req_u64(dc_obj, "baseline_dev_total", "root.dev_calibration")?,
        },
        g0_star: parse_arm(g0_obj, "root.g0_star")?,
        g1,
        g2,
        frozen_g0_fork,
        placebo_fork,
        external_lockbox,
        ledger_status: CampaignLedgerContext {
            prior_campaign_id: req_str(ledger_obj, "prior_campaign_id", "root.ledger_status")?,
            prior_campaign_status: req_str(
                ledger_obj,
                "prior_campaign_status",
                "root.ledger_status",
            )?,
            prior_latest_decision: req_str(
                ledger_obj,
                "prior_latest_decision",
                "root.ledger_status",
            )?,
            no_advance_streak: req_u64(ledger_obj, "no_advance_streak", "root.ledger_status")?,
            no_advance_limit: req_u64(ledger_obj, "no_advance_limit", "root.ledger_status")?,
        },
        artifact_digests,
    })
}

// ---------------------------------------------------------------------------
// Tamper-evident JSON serialization & SHA-256 seal verification
// ---------------------------------------------------------------------------

fn mcnemar_to_json(res: &ExactMcNemarResult) -> JsonValue {
    let mut m = BTreeMap::new();
    m.insert("n10_wins".to_string(), JsonValue::Int(res.n10_wins as i64));
    m.insert(
        "n01_losses".to_string(),
        JsonValue::Int(res.n01_losses as i64),
    );
    m.insert(
        "discordant_total".to_string(),
        JsonValue::Int(res.discordant_total as i64),
    );
    m.insert("net_gain".to_string(), JsonValue::Int(res.net_gain));
    m.insert("p_one_sided".to_string(), JsonValue::Float(res.p_one_sided));
    m.insert(
        "tail_numerator_decimal".to_string(),
        JsonValue::Str(res.tail_numerator_decimal.clone()),
    );
    m.insert(
        "denominator_pow2_exp".to_string(),
        JsonValue::Int(res.denominator_pow2_exp as i64),
    );
    JsonValue::Object(m)
}

fn opt_mcnemar_to_json(opt: &Option<ExactMcNemarResult>) -> JsonValue {
    opt.as_ref().map_or(JsonValue::Null, mcnemar_to_json)
}

pub fn verdict_to_unsealed_json(verdict: &RsiGateVerdict) -> JsonValue {
    let mut root = BTreeMap::new();
    root.insert("schema".to_string(), JsonValue::Str(verdict.schema.clone()));
    root.insert(
        "campaign_id".to_string(),
        JsonValue::Str(verdict.campaign_id.clone()),
    );
    root.insert(
        "wave_id".to_string(),
        JsonValue::Str(verdict.wave_id.clone()),
    );
    root.insert(
        "verdict".to_string(),
        JsonValue::Str(verdict.verdict.as_str().to_string()),
    );
    root.insert(
        "pipeline_valid".to_string(),
        JsonValue::Bool(verdict.pipeline_valid),
    );
    root.insert(
        "alpha_budget_valid".to_string(),
        JsonValue::Bool(verdict.alpha_budget_valid),
    );
    root.insert(
        "dev_calibration_valid".to_string(),
        JsonValue::Bool(verdict.dev_calibration_valid),
    );
    root.insert(
        "oof_36_zero_loss_verified".to_string(),
        JsonValue::Bool(verdict.oof_36_zero_loss_verified),
    );
    root.insert(
        "causal_inheritance_verified".to_string(),
        JsonValue::Bool(verdict.causal_inheritance_verified),
    );
    root.insert(
        "external_lockbox_confirmed".to_string(),
        JsonValue::Bool(verdict.external_lockbox_confirmed),
    );
    root.insert(
        "rule_kill_rate".to_string(),
        verdict
            .rule_kill_rate
            .map_or(JsonValue::Null, JsonValue::Float),
    );
    root.insert(
        "baseline_dev_rate".to_string(),
        verdict
            .baseline_dev_rate
            .map_or(JsonValue::Null, JsonValue::Float),
    );

    let mut contrasts = BTreeMap::new();
    contrasts.insert(
        "g1_vs_g0_dev_guard".to_string(),
        opt_mcnemar_to_json(&verdict.contrasts.g1_vs_g0_dev_guard),
    );
    contrasts.insert(
        "g1_vs_g0_eval_confirm".to_string(),
        opt_mcnemar_to_json(&verdict.contrasts.g1_vs_g0_eval_confirm),
    );
    contrasts.insert(
        "g2_vs_g1_dev_guard".to_string(),
        opt_mcnemar_to_json(&verdict.contrasts.g2_vs_g1_dev_guard),
    );
    contrasts.insert(
        "g2_vs_g1_eval_confirm".to_string(),
        opt_mcnemar_to_json(&verdict.contrasts.g2_vs_g1_eval_confirm),
    );
    contrasts.insert(
        "g2_vs_g0_eval_confirm".to_string(),
        opt_mcnemar_to_json(&verdict.contrasts.g2_vs_g0_eval_confirm),
    );
    contrasts.insert(
        "final_vs_frozen_g0_eval_confirm".to_string(),
        opt_mcnemar_to_json(&verdict.contrasts.final_vs_frozen_g0_eval_confirm),
    );
    contrasts.insert(
        "final_vs_placebo_eval_confirm".to_string(),
        opt_mcnemar_to_json(&verdict.contrasts.final_vs_placebo_eval_confirm),
    );
    contrasts.insert(
        "external_lockbox_vs_g0".to_string(),
        opt_mcnemar_to_json(&verdict.contrasts.external_lockbox_vs_g0),
    );
    root.insert("contrasts".to_string(), JsonValue::Object(contrasts));

    let mut ladder = BTreeMap::new();
    ladder.insert(
        "pipeline_valid".to_string(),
        JsonValue::Str(verdict.ladder.pipeline_valid.as_str().to_string()),
    );
    ladder.insert(
        "gen1_gain".to_string(),
        JsonValue::Str(verdict.ladder.gen1_gain.as_str().to_string()),
    );
    ladder.insert(
        "gen2_compounding".to_string(),
        JsonValue::Str(verdict.ladder.gen2_compounding.as_str().to_string()),
    );
    ladder.insert(
        "blind_external_lockbox".to_string(),
        JsonValue::Str(verdict.ladder.blind_external_lockbox.as_str().to_string()),
    );
    root.insert("ladder".to_string(), JsonValue::Object(ladder));

    let failures_arr: Vec<JsonValue> = verdict
        .failures
        .iter()
        .map(|f| {
            let mut fm = BTreeMap::new();
            fm.insert(
                "code".to_string(),
                JsonValue::Str(f.code.as_str().to_string()),
            );
            fm.insert(
                "severity".to_string(),
                JsonValue::Str(f.severity.as_str().to_string()),
            );
            fm.insert("detail".to_string(), JsonValue::Str(f.detail.clone()));
            JsonValue::Object(fm)
        })
        .collect();
    root.insert("failures".to_string(), JsonValue::Array(failures_arr));

    let mut policy_obj = BTreeMap::new();
    policy_obj.insert(
        "max_mcnemar_p1".to_string(),
        JsonValue::Float(verdict.policy.max_mcnemar_p1),
    );
    policy_obj.insert(
        "max_lockbox_mcnemar_p1".to_string(),
        JsonValue::Float(verdict.policy.max_lockbox_mcnemar_p1),
    );
    policy_obj.insert(
        "max_rule_kill_rate".to_string(),
        JsonValue::Float(verdict.policy.max_rule_kill_rate),
    );
    policy_obj.insert(
        "min_baseline_dev_rate".to_string(),
        JsonValue::Float(verdict.policy.min_baseline_dev_rate),
    );
    policy_obj.insert(
        "max_baseline_dev_rate".to_string(),
        JsonValue::Float(verdict.policy.max_baseline_dev_rate),
    );
    policy_obj.insert(
        "max_oof_gross_losses".to_string(),
        JsonValue::Int(verdict.policy.max_oof_gross_losses as i64),
    );
    root.insert("policy".to_string(), JsonValue::Object(policy_obj));

    JsonValue::Object(root)
}

/// Emit canonical tamper-evident pretty JSON with a trailing `receipt_sha256` seal over the
/// exact UTF-8 bytes of the unsealed body.
pub fn seal_verdict_json(verdict: &RsiGateVerdict) -> Result<(String, String), String> {
    let body = verdict_to_unsealed_json(verdict).to_pretty_string();
    assert_publication_hygiene(&body, "gate_verdict.json")?;
    let Some(prefix) = body.strip_suffix("\n}\n") else {
        return Err("unexpected canonical JSON closing delimiter".to_string());
    };
    let digest = sha256_hex(body.as_bytes());
    let sealed = format!("{prefix},\n  \"receipt_sha256\": \"{digest}\"\n}}\n");
    assert_publication_hygiene(&sealed, "gate_verdict.json")?;
    Ok((sealed, digest))
}

/// Independently verify the trailing SHA-256 tamper-evident seal on a `gate_verdict.json` payload.
pub fn verify_verdict_receipt_seal(raw: &str) -> Result<bool, String> {
    let parsed = parse_json(raw).map_err(|e| format!("invalid sealed verdict JSON: {e}"))?;
    let Some(expected_sha) = parsed.get("receipt_sha256").and_then(JsonValue::as_str) else {
        return Ok(false);
    };
    if !is_valid_sha256_hex(expected_sha) {
        return Ok(false);
    }
    let suffix = format!(",\n  \"receipt_sha256\": \"{expected_sha}\"\n}}\n");
    let Some(prefix) = raw.strip_suffix(&suffix) else {
        return Ok(false);
    };
    let reconstructed_body = format!("{prefix}\n}}\n");
    let actual_sha = sha256_hex(reconstructed_body.as_bytes());
    Ok(actual_sha == expected_sha)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn sha(ch: char) -> String {
        std::iter::repeat_n(ch, 64).collect()
    }

    pub(crate) fn passing_campaign(with_lockbox: bool, replay_refused: bool) -> RsiCampaignInput {
        RsiCampaignInput {
            campaign_id: "nemotron35-phase3-20261203".to_string(),
            wave_id: "wave-p3-fork-rsi".to_string(),
            regime: "sleep_consolidation".to_string(),
            scope_qualifier: "Dual-Spark Nemotron-3.5-Lightning forked-clone noble-ssa/0 RSI"
                .to_string(),
            target_provenance:
                "Pure binary noble-ssa/0 verifier self-discoveries (teacher_calls = 0)".to_string(),
            commit_sha: "abc12345".to_string(),
            updated_date: "2026-12-03".to_string(),
            teacher_calls: 0,
            alpha_budget: AlphaBudgetAccounting {
                existing_campaign_alpha_spent: 0.0,
                wave_alpha_budget: 0.05,
                wave_alpha_spent: 0.025,
                remaining_alpha: 0.025,
            },
            harness_health: HarnessHealthMetrics {
                positive_control_pass_rate: 1.0,
                think_truncation_rate: 0.0,
                answer_truncation_rate: 0.01,
                distinct_output_ratio: 0.96,
                unified_stage_caps_verified: true,
                in_repo_verifier_verified: true,
                exact_redteam_error_codes_verified: true,
                zero_split_overlap_verified: true,
            },
            dev_calibration: DevCalibrationMetrics {
                rule_kill_passed: 2,
                rule_kill_total: 48,
                baseline_dev_passed: 20,
                baseline_dev_total: 48,
            },
            g0_star: ArmAggregate {
                label: "G0*".to_string(),
                checkpoint_sha256: sha('0'),
                process_pid: Some(1001),
                dev_guard_passed: 20,
                dev_guard_total: 48,
                eval_confirm_passed: 26,
                eval_confirm_total: 64,
                oof_36: OofRetentionMetrics {
                    passed: 36,
                    total: 36,
                    gross_losses: 0,
                },
                optimizer_updates: 0,
            },
            g1: Some(GenerationArm {
                arm: ArmAggregate {
                    label: "G1".to_string(),
                    checkpoint_sha256: sha('1'),
                    process_pid: Some(2002),
                    dev_guard_passed: 28,
                    dev_guard_total: 48,
                    eval_confirm_passed: 36,
                    eval_confirm_total: 64,
                    oof_36: OofRetentionMetrics {
                        passed: 36,
                        total: 36,
                        gross_losses: 0,
                    },
                    optimizer_updates: 24,
                },
                parent_sha256: sha('0'),
                reloaded_in_fresh_process: true,
                vs_parent_dev_guard: PairedContrastCounts {
                    n10_wins: 9,
                    n01_losses: 1,
                },
                vs_g0_eval_confirm: PairedContrastCounts {
                    n10_wins: 11,
                    n01_losses: 1,
                },
                vs_parent_eval_confirm: None,
            }),
            g2: Some(GenerationArm {
                arm: ArmAggregate {
                    label: "G2".to_string(),
                    checkpoint_sha256: sha('2'),
                    process_pid: Some(3003),
                    dev_guard_passed: 34,
                    dev_guard_total: 48,
                    eval_confirm_passed: 44,
                    eval_confirm_total: 64,
                    oof_36: OofRetentionMetrics {
                        passed: 36,
                        total: 36,
                        gross_losses: 0,
                    },
                    optimizer_updates: 24,
                },
                parent_sha256: sha('1'),
                reloaded_in_fresh_process: true,
                vs_parent_dev_guard: PairedContrastCounts {
                    n10_wins: 7,
                    n01_losses: 1,
                },
                vs_g0_eval_confirm: PairedContrastCounts {
                    n10_wins: 19,
                    n01_losses: 1,
                },
                vs_parent_eval_confirm: Some(PairedContrastCounts {
                    n10_wins: 9,
                    n01_losses: 1,
                }),
            }),
            frozen_g0_fork: Some(ControlArm {
                arm: ArmAggregate {
                    label: "frozen_G0_fork".to_string(),
                    checkpoint_sha256: sha('f'),
                    process_pid: Some(4004),
                    dev_guard_passed: 27,
                    dev_guard_total: 48,
                    eval_confirm_passed: 35,
                    eval_confirm_total: 64,
                    oof_36: OofRetentionMetrics {
                        passed: 36,
                        total: 36,
                        gross_losses: 0,
                    },
                    optimizer_updates: 48,
                },
                matched_total_budget_verified: true,
                candidate_vs_control_eval_confirm: PairedContrastCounts {
                    n10_wins: 10,
                    n01_losses: 1,
                },
            }),
            placebo_fork: Some(ControlArm {
                arm: ArmAggregate {
                    label: "placebo_fork".to_string(),
                    checkpoint_sha256: sha('e'),
                    process_pid: Some(5005),
                    dev_guard_passed: 18,
                    dev_guard_total: 48,
                    eval_confirm_passed: 22,
                    eval_confirm_total: 64,
                    oof_36: OofRetentionMetrics {
                        passed: 36,
                        total: 36,
                        gross_losses: 0,
                    },
                    optimizer_updates: 48,
                },
                matched_total_budget_verified: true,
                candidate_vs_control_eval_confirm: PairedContrastCounts {
                    n10_wins: 23,
                    n01_losses: 1,
                },
            }),
            external_lockbox: if with_lockbox {
                Some(ExternalLockboxReceipt {
                    lockbox_id: "envlab-noble-ssa0-lockbox-v1".to_string(),
                    seed_domain: "envlab_noble_ssa0_lockbox_v1".to_string(),
                    expected_stripped_empty: true,
                    single_use_second_replay_refused: replay_refused,
                    aggregate_only_verified: true,
                    baseline_passed: 14,
                    candidate_passed: 24,
                    total: 32,
                    candidate_vs_baseline: PairedContrastCounts {
                        n10_wins: 11,
                        n01_losses: 1,
                    },
                    environment_lab_passed: true,
                    environment_lab_decision: "ADVANCE_BLIND_LOCKBOX".to_string(),
                    receipt_sha256: Some(sha('a')),
                })
            } else {
                None
            },
            ledger_status: CampaignLedgerContext {
                prior_campaign_id: "beyond-rules-20261122".to_string(),
                prior_campaign_status: "ACTIVE".to_string(),
                prior_latest_decision: "ADVANCE".to_string(),
                no_advance_streak: 0,
                no_advance_limit: 5,
            },
            artifact_digests: vec![NamedDigest {
                rel_path: "data/evidence/nemotron_rsi_phase3/gen2_receipt.json".to_string(),
                sha256: sha('b'),
            }],
        }
    }

    #[test]
    fn exact_mcnemar_matches_known_values_and_large_n() {
        let zero = exact_mcnemar_one_sided(0, 0).expect("zero");
        assert_eq!(zero.p_one_sided, 1.0);
        assert_eq!(zero.tail_numerator_decimal, "1");

        // Vault Note 65: 9W:3L -> 299 / 4096 = 0.072998046875
        let w8 = exact_mcnemar_one_sided(9, 3).expect("9v3");
        assert_eq!(w8.tail_numerator_decimal, "299");
        assert_eq!(w8.denominator_pow2_exp, 12);
        assert!((w8.p_one_sided - 299.0 / 4096.0).abs() < 1e-15);

        // Wave E3: 14W:0L -> 1 / 16384 = 6.103515625e-5
        let e3 = exact_mcnemar_one_sided(14, 0).expect("14v0");
        assert_eq!(e3.tail_numerator_decimal, "1");
        assert_eq!(e3.denominator_pow2_exp, 14);
        assert!((e3.p_one_sided - 1.0 / 16384.0).abs() < 1e-18);

        // Large n = 200 (exceeds u128!): 120W vs 80L -> exact integer numerator & float parity
        let large = exact_mcnemar_one_sided(120, 80).expect("120v80");
        assert_eq!(large.discordant_total, 200);
        assert_eq!(large.net_gain, 40);
        assert_eq!(
            large.tail_numerator_decimal,
            "4567846729362602892569810950436436177045465453302497603528"
        );
        assert!((large.p_one_sided - 0.0028425779983751527).abs() < 1e-15);

        // Extreme n = 1500: symmetric 750 vs 750 -> > 0.50 (exact 0.5 + C(1500,750)/2^1501)
        let sym = exact_mcnemar_one_sided(750, 750).expect("750v750");
        assert!(sym.p_one_sided > 0.5 && sym.p_one_sided < 0.52);
    }

    #[test]
    fn verdict_transitions_and_tamper_evident_seal() {
        let policy = RsiGatePolicy::default();

        // 1. No lockbox yet -> ReadyForExternalLockbox
        let ready = evaluate_rsi_campaign(&passing_campaign(false, false), &policy).expect("ready");
        assert_eq!(ready.verdict, RsiVerdict::ReadyForExternalLockbox);
        assert!(ready.causal_inheritance_verified);
        assert!(!ready.external_lockbox_confirmed);

        // 2. Lockbox passed, but 2nd replay refusal NOT verified -> MUST NOT confirm!
        let unrefused =
            evaluate_rsi_campaign(&passing_campaign(true, false), &policy).expect("unrefused");
        assert_eq!(unrefused.verdict, RsiVerdict::HoldStayDev);
        assert!(unrefused
            .failures
            .iter()
            .any(|f| f.code == GateFailureCode::LockboxReplayRefusalUnverified));

        // 3. Lockbox passed AND 2nd replay refused -> WeightRsiConfirmed!
        let confirmed =
            evaluate_rsi_campaign(&passing_campaign(true, true), &policy).expect("confirmed");
        assert_eq!(confirmed.verdict, RsiVerdict::WeightRsiConfirmed);
        assert!(confirmed.external_lockbox_confirmed);
        assert!(confirmed.failures.is_empty());

        let (sealed, digest) = seal_verdict_json(&confirmed).expect("seal");
        assert!(is_valid_sha256_hex(&digest));
        assert!(verify_verdict_receipt_seal(&sealed).expect("verify intact"));

        let tampered = sealed.replace("WEIGHT_RSI_CONFIRMED", "HOLD_STAY_DEV");
        assert!(!verify_verdict_receipt_seal(&tampered).expect("verify tampered"));
    }

    #[test]
    fn void_defects_and_hold_guards_fail_closed() {
        let policy = RsiGatePolicy::default();

        // Alpha spent on existing campaign -> VoidHarnessDefect
        let mut bad_alpha = passing_campaign(true, true);
        bad_alpha.alpha_budget.existing_campaign_alpha_spent = 0.001;
        let v = evaluate_rsi_campaign(&bad_alpha, &policy).expect("alpha");
        assert_eq!(v.verdict, RsiVerdict::VoidHarnessDefect);
        assert!(v
            .failures
            .iter()
            .any(|f| f.code == GateFailureCode::ExistingCampaignAlphaSpent));

        // Rule-kill > 25% -> VoidHarnessDefect
        let mut bad_rk = passing_campaign(true, true);
        bad_rk.dev_calibration.rule_kill_passed = 13;
        bad_rk.dev_calibration.rule_kill_total = 48;
        let v = evaluate_rsi_campaign(&bad_rk, &policy).expect("rk");
        assert_eq!(v.verdict, RsiVerdict::VoidHarnessDefect);
        assert!(v
            .failures
            .iter()
            .any(|f| f.code == GateFailureCode::RuleKillExceeded));

        // Baseline band > 70% -> VoidHarnessDefect
        let mut bad_band = passing_campaign(true, true);
        bad_band.dev_calibration.baseline_dev_passed = 40;
        bad_band.dev_calibration.baseline_dev_total = 48;
        let v = evaluate_rsi_campaign(&bad_band, &policy).expect("band");
        assert_eq!(v.verdict, RsiVerdict::VoidHarnessDefect);
        assert!(v
            .failures
            .iter()
            .any(|f| f.code == GateFailureCode::BaselineBandOutOfRange));

        // OOF_36 1 gross loss -> HoldStayDev
        let mut bad_oof = passing_campaign(true, true);
        if let Some(ref mut g2) = bad_oof.g2 {
            g2.arm.oof_36.gross_losses = 1;
            g2.arm.oof_36.passed = 35;
        }
        let v = evaluate_rsi_campaign(&bad_oof, &policy).expect("oof");
        assert_eq!(v.verdict, RsiVerdict::HoldStayDev);
        assert!(!v.oof_36_zero_loss_verified);
        assert!(v
            .failures
            .iter()
            .any(|f| f.code == GateFailureCode::Oof36RetentionRegression));
    }

    #[test]
    fn aggregate_only_firewall_rejects_raw_trajectory_keys() {
        let poisoned = r#"{"campaign_id":"x","eval_rows":[{"id":"t1","raw_output":"fn a(){}"}]}"#;
        let err = parse_rsi_campaign_json(poisoned).expect_err("must reject eval_rows");
        assert!(err.contains("eval_rows"));
    }
}
