//! Deterministic `AGENTS.md §8` Plain-English Report & `AGENTS.md §6` Aggregate-Only
//! AsciiDoc Mneme Vault Note Renderer + Sealed Campaign Gate Publication Shell.
//!
//! Strictly aggregate-only, zero host-local paths, zero trajectory details, zero panics.

use crate::rsi_gate::{
    assert_publication_hygiene, evaluate_rsi_campaign, parse_rsi_campaign_json, seal_verdict_json,
    ExactMcNemarResult, RsiCampaignInput, RsiGatePolicy, RsiGateVerdict, RsiVerdict,
};
use crate::sha256::sha256_hex;
use crate::ArtifactDigest;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct GateRsiCampaignOptions {
    pub input_path: PathBuf,
    pub out_dir: PathBuf,
    pub policy: RsiGatePolicy,
}

#[derive(Debug, Clone)]
pub struct GateRsiCampaignSummary {
    pub verdict: RsiGateVerdict,
    pub receipt_sha256: String,
    pub complete_written: bool,
    pub artifacts: Vec<ArtifactDigest>,
}

fn pct(passed: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (passed as f64 * 100.0) / total as f64
    }
}

fn unicode_bar(passed: u64, total: u64, width: usize) -> String {
    if total == 0 {
        return "░".repeat(width);
    }
    let frac = (passed as f64 / total as f64).clamp(0.0, 1.0);
    let filled = (frac * width as f64).round() as usize;
    let filled = filled.min(width);
    let empty = width.saturating_sub(filled);
    format!("{}{}", "█".repeat(filled), "░".repeat(empty))
}

fn plain_luck_phrase(res: &ExactMcNemarResult) -> String {
    let p_pct = res.p_one_sided * 100.0;
    if p_pct < 0.1 {
        format!("p1 = {:.2e} (<0.1% chance this was luck)", res.p_one_sided)
    } else if p_pct < 1.0 {
        format!(
            "p1 = {:.4} ({:.2}% chance this was luck)",
            res.p_one_sided, p_pct
        )
    } else if p_pct <= 5.0 {
        format!(
            "p1 = {:.4} ({:.1}% chance this was luck)",
            res.p_one_sided, p_pct
        )
    } else {
        format!(
            "p1 = {:.4} ({:.1}% chance this was luck — not proven yet)",
            res.p_one_sided, p_pct
        )
    }
}

fn chat_badge(passed: u64, total: u64, gross_losses: u64) -> String {
    if gross_losses == 0 {
        format!("✅ 0 lost ({passed}/{total})")
    } else {
        format!("❌ {gross_losses} lost ({passed}/{total})")
    }
}

fn ledger_footer(input: &RsiCampaignInput, verdict: &RsiGateVerdict) -> String {
    let l = &input.ledger_status;
    let ab = &input.alpha_budget;
    format!(
        "Ledger (`AGENTS.md §2.8`): prior_campaign=`{}` (`{}`, latest=`{}`) | wave=`{}` verdict=`{}` | remaining_alpha=`{:.4}` (existing_campaign_alpha_spent=`{:.4}`) | no_advance_streak=`{}/{}`.",
        l.prior_campaign_id,
        l.prior_campaign_status,
        l.prior_latest_decision,
        input.wave_id,
        verdict.verdict.as_str(),
        ab.remaining_alpha,
        ab.existing_campaign_alpha_spent,
        l.no_advance_streak,
        l.no_advance_limit
    )
}

/// Deterministically render the standardized `AGENTS.md §8` Plain-English Markdown report.
pub fn render_plain_english_report(
    input: &RsiCampaignInput,
    verdict: &RsiGateVerdict,
) -> Result<String, String> {
    let mut out = String::new();

    let (smarter_answer, next_step) = match verdict.verdict {
        RsiVerdict::WeightRsiConfirmed => (
            "YES — the self-trained AI compounded across two generations, beat both matched-budget and wrong-answer controls, and passed the blind single-use external lockbox with 2nd-replay refusal verified.",
            "Archive this sealed confirmation receipt into the Mneme vault and queue production candidate-bundle checks.",
        ),
        RsiVerdict::ReadyForExternalLockbox => (
            "SO FAR YES (ready for the final blind exam) — the AI compounded across G0* -> G1 -> G2, beat both controls, and kept 100% of its chat skills.",
            "Spend the blind single-use external `environment-lab` lockbox ONCE to test for `WEIGHT_RSI_CONFIRMED`.",
        ),
        RsiVerdict::HoldStayDev => (
            "NOT YET (or too close to call) — the test harness was healthy, but the candidate did not clear every statistical, control, retention, or lockbox bar.",
            "Keep iterating on DEV tasks without touching or spending any blind lockbox.",
        ),
        RsiVerdict::VoidHarnessDefect => (
            "NO (INVALID TEST — harness or calibration defect) — a safety, truncation, overlap, alpha-budget, or difficulty-band rule tripped, so these scores cannot be trusted.",
            "Fix the failed harness/calibration invariant(s) listed below and re-run the G0 smoke check before any new experiment.",
        ),
    };

    out.push_str(&format!(
        "## Plain-English RSI Gate Report: `{}` (`{}`)\n\n",
        input.wave_id,
        verdict.verdict.as_str()
    ));

    // 1. Bottom Line First (2-3 plain sentences)
    out.push_str("### Bottom Line\n");
    out.push_str(&format!(
        "- **What we tested:** {} (target source: {}; `teacher_calls = {}`).\n",
        input.scope_qualifier, input.target_provenance, input.teacher_calls
    ));
    out.push_str(&format!(
        "- **Did the AI actually get smarter on its own?** {}\n",
        smarter_answer
    ));
    out.push_str(&format!("- **What happens next:** {}\n\n", next_step));

    // 2. "How Close Are We to Provable RSI?" Progress Ladder
    out.push_str("### How Close Are We to Provable RSI?\n\n");
    out.push_str("| Step | Plain-English Milestone | Status |\n");
    out.push_str("|---|---|---|\n");
    out.push_str(&format!(
        "| **1. Pipeline Valid** | Test harness passes live smoke, low truncation (`<= 5%`), rule-kill (`<= 25%`), baseline band (`15%–70%`), `0%` split overlap, and `0.0` prior-campaign alpha spent | {} |\n",
        verdict.ladder.pipeline_valid.badge()
    ));
    out.push_str(&format!(
        "| **2. 1st-Gen Weight Gain (`G0* → G1`)** | Self-trained AI solves clearly more brand-new problems than baseline in a fresh process with `0` chat skills lost | {} |\n",
        verdict.ladder.gen1_gain.badge()
    ));
    out.push_str(&format!(
        "| **3. 2nd-Gen Compounding (`G1 → G2` + Controls)** | Gen 2 builds on Gen 1 and beats both a matched-budget frozen-`G0*` copy and a wrong-answer placebo | {} |\n",
        verdict.ladder.gen2_compounding.badge()
    ));
    out.push_str(&format!(
        "| **4. Blind External Lockbox (`WEIGHT_RSI_CONFIRMED`)** | Independent outside exam (`expected == {{}}`, single-use 2nd replay refused) confirms the gain is real | {} |\n\n",
        verdict.ladder.blind_external_lockbox.badge()
    ));

    // 3. Plain-English Scoreboard Table
    out.push_str("### Plain-English Scoreboard\n\n");
    out.push_str(
        "| AI Version | Exam Score | Problems Fixed (`+`) | Problems Broken (`-`) | Net Gain | Chance of Luck (exact McNemar `p1`) | Chat Skills Kept? (`OOF_36`) |\n",
    );
    out.push_str("|---|---:|---:|---:|---:|---|---|\n");

    let g0 = &input.g0_star;
    out.push_str(&format!(
        "| **Baseline AI (`{}`)** | **{}/{}** ({:.1}%) | — | — | — | Baseline reference | {} |\n",
        g0.label,
        g0.eval_confirm_passed,
        g0.eval_confirm_total,
        pct(g0.eval_confirm_passed, g0.eval_confirm_total),
        chat_badge(g0.oof_36.passed, g0.oof_36.total, g0.oof_36.gross_losses),
    ));

    if let (Some(g1), Some(c)) = (&input.g1, &verdict.contrasts.g1_vs_g0_eval_confirm) {
        out.push_str(&format!(
            "| **Self-Trained Gen 1 (`{}`)** | **{}/{}** ({:.1}%) | +{} | -{} | {:+} | {} | {} |\n",
            g1.arm.label,
            g1.arm.eval_confirm_passed,
            g1.arm.eval_confirm_total,
            pct(g1.arm.eval_confirm_passed, g1.arm.eval_confirm_total),
            c.n10_wins,
            c.n01_losses,
            c.net_gain,
            plain_luck_phrase(c),
            chat_badge(
                g1.arm.oof_36.passed,
                g1.arm.oof_36.total,
                g1.arm.oof_36.gross_losses
            ),
        ));
    }

    if let (Some(g2), Some(c)) = (&input.g2, &verdict.contrasts.g2_vs_g0_eval_confirm) {
        out.push_str(&format!(
            "| **Self-Trained Gen 2 (`{}`)** | **{}/{}** ({:.1}%) | +{} | -{} | {:+} | {} | {} |\n",
            g2.arm.label,
            g2.arm.eval_confirm_passed,
            g2.arm.eval_confirm_total,
            pct(g2.arm.eval_confirm_passed, g2.arm.eval_confirm_total),
            c.n10_wins,
            c.n01_losses,
            c.net_gain,
            plain_luck_phrase(c),
            chat_badge(
                g2.arm.oof_36.passed,
                g2.arm.oof_36.total,
                g2.arm.oof_36.gross_losses
            ),
        ));
    }

    if let (Some(fr), Some(c)) = (
        &input.frozen_g0_fork,
        &verdict.contrasts.final_vs_frozen_g0_eval_confirm,
    ) {
        out.push_str(&format!(
            "| **Matched-Budget Frozen-G0 Control (`{}`)** | {}/{} ({:.1}%) | Candidate +{} | Candidate -{} | Candidate {:+} | {} | {} |\n",
            fr.arm.label,
            fr.arm.eval_confirm_passed,
            fr.arm.eval_confirm_total,
            pct(fr.arm.eval_confirm_passed, fr.arm.eval_confirm_total),
            c.n10_wins,
            c.n01_losses,
            c.net_gain,
            plain_luck_phrase(c),
            chat_badge(
                fr.arm.oof_36.passed,
                fr.arm.oof_36.total,
                fr.arm.oof_36.gross_losses
            ),
        ));
    }

    if let (Some(pl), Some(c)) = (
        &input.placebo_fork,
        &verdict.contrasts.final_vs_placebo_eval_confirm,
    ) {
        out.push_str(&format!(
            "| **Wrong-Answer Placebo Control (`{}`)** | {}/{} ({:.1}%) | Candidate +{} | Candidate -{} | Candidate {:+} | {} | {} |\n",
            pl.arm.label,
            pl.arm.eval_confirm_passed,
            pl.arm.eval_confirm_total,
            pct(pl.arm.eval_confirm_passed, pl.arm.eval_confirm_total),
            c.n10_wins,
            c.n01_losses,
            c.net_gain,
            plain_luck_phrase(c),
            chat_badge(
                pl.arm.oof_36.passed,
                pl.arm.oof_36.total,
                pl.arm.oof_36.gross_losses
            ),
        ));
    }

    if let (Some(lb), Some(c)) = (
        &input.external_lockbox,
        &verdict.contrasts.external_lockbox_vs_g0,
    ) {
        let replay_note = if lb.single_use_second_replay_refused {
            "✅ 2nd replay refused"
        } else {
            "❌ 2nd replay NOT refused"
        };
        out.push_str(&format!(
            "| **Blind External Lockbox (`{}`)** | **{}/{}** vs {}/{} ({:.1}%) | +{} | -{} | {:+} | {} | {} |\n",
            lb.lockbox_id,
            lb.candidate_passed,
            lb.total,
            lb.baseline_passed,
            lb.total,
            pct(lb.candidate_passed, lb.total),
            c.n10_wins,
            c.n01_losses,
            c.net_gain,
            plain_luck_phrase(c),
            replay_note,
        ));
    }

    // 4. Visual Chart
    out.push_str("\n### Visual Score Comparison\n```text\n");
    out.push_str(&format!(
        "{:<24} {}  {:>3}/{:<3} ({:5.1}%)\n",
        "Baseline AI (G0*)",
        unicode_bar(g0.eval_confirm_passed, g0.eval_confirm_total, 24),
        g0.eval_confirm_passed,
        g0.eval_confirm_total,
        pct(g0.eval_confirm_passed, g0.eval_confirm_total)
    ));
    if let Some(g1) = &input.g1 {
        out.push_str(&format!(
            "{:<24} {}  {:>3}/{:<3} ({:5.1}%)\n",
            "Self-Trained Gen 1",
            unicode_bar(g1.arm.eval_confirm_passed, g1.arm.eval_confirm_total, 24),
            g1.arm.eval_confirm_passed,
            g1.arm.eval_confirm_total,
            pct(g1.arm.eval_confirm_passed, g1.arm.eval_confirm_total)
        ));
    }
    if let Some(g2) = &input.g2 {
        out.push_str(&format!(
            "{:<24} {}  {:>3}/{:<3} ({:5.1}%)\n",
            "Self-Trained Gen 2",
            unicode_bar(g2.arm.eval_confirm_passed, g2.arm.eval_confirm_total, 24),
            g2.arm.eval_confirm_passed,
            g2.arm.eval_confirm_total,
            pct(g2.arm.eval_confirm_passed, g2.arm.eval_confirm_total)
        ));
    }
    if let Some(fr) = &input.frozen_g0_fork {
        out.push_str(&format!(
            "{:<24} {}  {:>3}/{:<3} ({:5.1}%)\n",
            "Frozen-G0 Control",
            unicode_bar(fr.arm.eval_confirm_passed, fr.arm.eval_confirm_total, 24),
            fr.arm.eval_confirm_passed,
            fr.arm.eval_confirm_total,
            pct(fr.arm.eval_confirm_passed, fr.arm.eval_confirm_total)
        ));
    }
    if let Some(pl) = &input.placebo_fork {
        out.push_str(&format!(
            "{:<24} {}  {:>3}/{:<3} ({:5.1}%)\n",
            "Wrong-Answer Placebo",
            unicode_bar(pl.arm.eval_confirm_passed, pl.arm.eval_confirm_total, 24),
            pl.arm.eval_confirm_passed,
            pl.arm.eval_confirm_total,
            pct(pl.arm.eval_confirm_passed, pl.arm.eval_confirm_total)
        ));
    }
    if let Some(lb) = &input.external_lockbox {
        out.push_str(&format!(
            "{:<24} {}  {:>3}/{:<3} ({:5.1}%)\n",
            "Blind Lockbox Candidate",
            unicode_bar(lb.candidate_passed, lb.total, 24),
            lb.candidate_passed,
            lb.total,
            pct(lb.candidate_passed, lb.total)
        ));
    }
    out.push_str("```\n\n");

    // 5. What We Learned & What Happens Next (<= 3 bullets) + AGENTS.md §2.8 footer
    out.push_str("### What We Learned & What Happens Next\n");
    let rk_pct = verdict.rule_kill_rate.map_or(0.0, |r| r * 100.0);
    let base_pct = verdict.baseline_dev_rate.map_or(0.0, |r| r * 100.0);
    out.push_str(&format!(
        "1. **Calibration & Guardrails:** Rule-based shortcut solved **{:.1}%** (limit `<= 25%`), baseline DEV score was **{:.1}%** (target `15%–70%`), and `OOF_36` zero-loss retention is **{}**.\n",
        rk_pct,
        base_pct,
        if verdict.oof_36_zero_loss_verified {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    if verdict.failures.is_empty() {
        out.push_str(
            "2. **Gate Audit:** All statistical, causal-inheritance, alpha-budget (`0.0` prior-campaign spent), and hygiene checks passed with **0** failure codes.\n",
        );
    } else {
        let codes: Vec<&str> = verdict.failures.iter().map(|f| f.code.as_str()).collect();
        out.push_str(&format!(
            "2. **Blocking Gate Codes ({}):** `{}`.\n",
            codes.len(),
            codes.join("`, `")
        ));
    }
    out.push_str(&format!("3. **Next Action:** {}\n\n", next_step));
    out.push_str(&ledger_footer(input, verdict));
    out.push('\n');

    assert_publication_hygiene(&out, "plain_english_report.md")?;
    Ok(out)
}

/// Deterministically render an aggregate-only AsciiDoc Mneme vault note (`AGENTS.md §6`).
pub fn render_vault_note_adoc(
    input: &RsiCampaignInput,
    verdict: &RsiGateVerdict,
    receipt_sha256: &str,
) -> Result<String, String> {
    let mut out = String::new();
    out.push_str(&format!(
        "= Vault Note: {} ({}) — {}\n",
        input.wave_id,
        input.campaign_id,
        verdict.verdict.as_str()
    ));
    out.push_str(&format!(":revdate: {}\n", input.updated_date));
    out.push_str(":scope: project:rsi-lab\n");
    out.push_str(&format!(":campaign: {}\n", input.campaign_id));
    out.push_str(&format!(":regime: {}\n", input.regime));
    out.push_str(&format!(":verdict: {}\n", verdict.verdict.as_str()));
    out.push_str(&format!(":commit: {}\n\n", input.commit_sha));

    out.push_str("== Plain-English Takeaway\n\n");
    out.push_str(&format!(
        "Executed deterministic `research-lab gate-rsi-campaign` statistical-governance evaluation for wave `{}` under scope *{}* (target provenance: *{}*; `teacher_calls = {}`; `existing_campaign_alpha_spent = {:.4}`).\n\n",
        input.wave_id,
        input.scope_qualifier,
        input.target_provenance,
        input.teacher_calls,
        input.alpha_budget.existing_campaign_alpha_spent
    ));
    out.push_str(&format!(
        "Verdict: **`{}`** (pipeline_valid=`{}`, dev_calibration_valid=`{}`, oof_36_zero_loss=`{}`, causal_inheritance=`{}`, external_lockbox_confirmed=`{}`).\n\n",
        verdict.verdict.as_str(),
        verdict.pipeline_valid,
        verdict.dev_calibration_valid,
        verdict.oof_36_zero_loss_verified,
        verdict.causal_inheritance_verified,
        verdict.external_lockbox_confirmed
    ));

    out.push_str("== Statistical Governance & Causal-Inheritance Matrix\n\n");
    out.push_str("[cols=\"2,1,1,1,2,1\",options=\"header\"]\n|===\n");
    out.push_str("| Contrast | W / L | Net | Exact `p1` | Exact Fraction | Gate |\n");

    let rows: [(&str, &Option<ExactMcNemarResult>, f64); 6] = [
        (
            "G1 vs G0* (DEV_GUARD)",
            &verdict.contrasts.g1_vs_g0_dev_guard,
            verdict.policy.max_mcnemar_p1,
        ),
        (
            "G1 vs G0* (EVAL_CONFIRM)",
            &verdict.contrasts.g1_vs_g0_eval_confirm,
            verdict.policy.max_mcnemar_p1,
        ),
        (
            "G2 vs G0* (EVAL_CONFIRM)",
            &verdict.contrasts.g2_vs_g0_eval_confirm,
            verdict.policy.max_mcnemar_p1,
        ),
        (
            "Candidate vs frozen_G0_fork (EVAL_CONFIRM)",
            &verdict.contrasts.final_vs_frozen_g0_eval_confirm,
            verdict.policy.max_mcnemar_p1,
        ),
        (
            "Candidate vs placebo_fork (EVAL_CONFIRM)",
            &verdict.contrasts.final_vs_placebo_eval_confirm,
            verdict.policy.max_mcnemar_p1,
        ),
        (
            "Blind External Lockbox vs G0*",
            &verdict.contrasts.external_lockbox_vs_g0,
            verdict.policy.max_lockbox_mcnemar_p1,
        ),
    ];

    for (label, maybe_res, max_p) in rows {
        if let Some(c) = maybe_res {
            let status = if c.net_gain > 0 && c.p_one_sided <= max_p {
                "PASS"
            } else {
                "HOLD"
            };
            out.push_str(&format!(
                "| `{}` | `{} / {}` | `{:+}` | `{:.6}` | `{} / 2^{}` | `{}` |\n",
                label,
                c.n10_wins,
                c.n01_losses,
                c.net_gain,
                c.p_one_sided,
                c.tail_numerator_decimal,
                c.denominator_pow2_exp,
                status
            ));
        }
    }
    out.push_str("|===\n\n");

    out.push_str("== Gate Checks & Calibration Audit\n\n");
    out.push_str(&format!(
        "* Rule-kill solve rate: `{}/{}` (`{:.2}%`, bound `<= {:.0}%`)\n",
        input.dev_calibration.rule_kill_passed,
        input.dev_calibration.rule_kill_total,
        verdict.rule_kill_rate.map_or(0.0, |r| r * 100.0),
        verdict.policy.max_rule_kill_rate * 100.0
    ));
    out.push_str(&format!(
        "* Baseline DEV band: `{}/{}` (`{:.2}%`, required `{:.0}%–{:.0}%`)\n",
        input.dev_calibration.baseline_dev_passed,
        input.dev_calibration.baseline_dev_total,
        verdict.baseline_dev_rate.map_or(0.0, |r| r * 100.0),
        verdict.policy.min_baseline_dev_rate * 100.0,
        verdict.policy.max_baseline_dev_rate * 100.0
    ));
    out.push_str(&format!(
        "* Alpha budget: `existing_campaign_alpha_spent = {:.4}`, `wave_alpha_budget = {:.4}`, `wave_alpha_spent = {:.4}`, `remaining_alpha = {:.4}`\n",
        input.alpha_budget.existing_campaign_alpha_spent,
        input.alpha_budget.wave_alpha_budget,
        input.alpha_budget.wave_alpha_spent,
        input.alpha_budget.remaining_alpha
    ));
    out.push_str(&format!(
        "* Harness health: `positive_control = {:.1}%`, `think_trunc = {:.2}%`, `answer_trunc = {:.2}%`, `distinct_ratio = {:.1}%`, `zero_split_overlap = {}`\n",
        input.harness_health.positive_control_pass_rate * 100.0,
        input.harness_health.think_truncation_rate * 100.0,
        input.harness_health.answer_truncation_rate * 100.0,
        input.harness_health.distinct_output_ratio * 100.0,
        input.harness_health.zero_split_overlap_verified
    ));
    if let Some(lb) = &input.external_lockbox {
        out.push_str(&format!(
            "* External lockbox `{}` (`{}`): `expected_stripped_empty = {}`, `single_use_second_replay_refused = {}`, `aggregate_only = {}`, `decision = {}`\n",
            lb.lockbox_id,
            lb.seed_domain,
            lb.expected_stripped_empty,
            lb.single_use_second_replay_refused,
            lb.aggregate_only_verified,
            lb.environment_lab_decision
        ));
    }
    if verdict.failures.is_empty() {
        out.push_str("* Diagnostic failures: `0` (all invariants satisfied)\n\n");
    } else {
        out.push_str("\n=== Diagnostic Failure Codes\n\n");
        for f in &verdict.failures {
            out.push_str(&format!(
                "* `{}` (`{}`): {}\n",
                f.code.as_str(),
                f.severity.as_str(),
                f.detail
            ));
        }
        out.push('\n');
    }

    out.push_str("== Sealed Artifacts & SHA-256 Receipts\n\n");
    out.push_str(&format!(
        "* `gate_verdict.json` (`receipt_sha256 = {}`)\n",
        receipt_sha256
    ));
    out.push_str(&format!(
        "* `G0*` checkpoint (`sha256 = {}`)\n",
        input.g0_star.checkpoint_sha256
    ));
    if let Some(g1) = &input.g1 {
        out.push_str(&format!(
            "* `G1` checkpoint (`sha256 = {}`, `optimizer_updates = {}`)\n",
            g1.arm.checkpoint_sha256, g1.arm.optimizer_updates
        ));
    }
    if let Some(g2) = &input.g2 {
        out.push_str(&format!(
            "* `G2` checkpoint (`sha256 = {}`, `optimizer_updates = {}`)\n",
            g2.arm.checkpoint_sha256, g2.arm.optimizer_updates
        ));
    }
    for d in &input.artifact_digests {
        out.push_str(&format!("* `{}` (`sha256 = {}`)\n", d.rel_path, d.sha256));
    }

    out.push_str("\n== Campaign Ledger Footer\n\n");
    out.push_str(&ledger_footer(input, verdict));
    out.push('\n');

    assert_publication_hygiene(&out, "vault_note.adoc")?;
    Ok(out)
}

/// Imperative shell: evaluate a sealed campaign JSON file, verify zero host-path / trajectory
/// leakage, write `gate_verdict.json`, `plain_english_report.md`, `vault_note.adoc`, and
/// (unless `VoidHarnessDefect`) `COMPLETE` strictly last.
pub fn run_gate_rsi_campaign(
    opts: &GateRsiCampaignOptions,
) -> Result<GateRsiCampaignSummary, String> {
    if opts.out_dir.exists() {
        let mut entries = fs::read_dir(&opts.out_dir)
            .map_err(|e| format!("failed inspecting output dir: {e}"))?;
        if entries.next().is_some() {
            return Err(
                "output directory already exists and is non-empty; choose a fresh --out directory"
                    .to_string(),
            );
        }
    }

    let raw_input = fs::read_to_string(&opts.input_path)
        .map_err(|e| format!("failed reading input receipt: {e}"))?;
    let input = parse_rsi_campaign_json(&raw_input)?;
    let verdict = evaluate_rsi_campaign(&input, &opts.policy)?;

    let (sealed_json, receipt_sha256) = seal_verdict_json(&verdict)?;
    let plain_md = render_plain_english_report(&input, &verdict)?;
    let vault_adoc = render_vault_note_adoc(&input, &verdict, &receipt_sha256)?;

    assert_publication_hygiene(&sealed_json, "gate_verdict.json")?;
    assert_publication_hygiene(&plain_md, "plain_english_report.md")?;
    assert_publication_hygiene(&vault_adoc, "vault_note.adoc")?;

    fs::create_dir_all(&opts.out_dir)
        .map_err(|e| format!("failed creating output directory: {e}"))?;

    let payload_files = [
        ("gate_verdict.json", sealed_json.as_bytes()),
        ("plain_english_report.md", plain_md.as_bytes()),
        ("vault_note.adoc", vault_adoc.as_bytes()),
    ];

    let mut artifacts = Vec::new();
    let mut complete_body = format!(
        "status: COMPLETE\nschema: research-lab.rsi-campaign-gate.v1\nverdict: {}\nreceipt_sha256: {}\n",
        verdict.verdict.as_str(),
        receipt_sha256
    );
    for (fname, bytes) in payload_files {
        let path = opts.out_dir.join(fname);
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

    let complete_written = verdict.verdict.emits_complete_marker();
    if complete_written {
        assert_publication_hygiene(&complete_body, "COMPLETE")?;
        fs::write(opts.out_dir.join("COMPLETE"), complete_body.as_bytes())
            .map_err(|e| format!("failed writing COMPLETE marker: {e}"))?;
    }

    Ok(GateRsiCampaignSummary {
        verdict,
        receipt_sha256,
        complete_written,
        artifacts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rsi_gate::tests::passing_campaign;

    #[test]
    fn renders_plain_english_and_asciidoc_cleanly_without_host_paths() {
        let input = passing_campaign(true, true);
        let verdict = evaluate_rsi_campaign(&input, &RsiGatePolicy::default()).expect("eval");
        let (_, sha) = seal_verdict_json(&verdict).expect("seal");

        let md = render_plain_english_report(&input, &verdict).expect("md");
        assert!(md.contains("### Bottom Line"));
        assert!(md.contains("### How Close Are We to Provable RSI?"));
        assert!(md.contains("WEIGHT_RSI_CONFIRMED"));
        assert!(md.contains("Ledger (`AGENTS.md §2.8`)"));
        assert!(md.contains("█"));
        assert_publication_hygiene(&md, "md").expect("hygiene md");

        let adoc = render_vault_note_adoc(&input, &verdict, &sha).expect("adoc");
        assert!(adoc.contains("= Vault Note: wave-p3-fork-rsi"));
        assert!(adoc.contains(":scope: project:rsi-lab"));
        assert!(adoc.contains("== Statistical Governance & Causal-Inheritance Matrix"));
        assert!(adoc.contains("single_use_second_replay_refused = true"));
        assert!(adoc.contains(&sha));
        assert_publication_hygiene(&adoc, "adoc").expect("hygiene adoc");
    }

    #[test]
    fn rejects_host_local_path_in_rendered_outputs() {
        let mut input = passing_campaign(true, true);
        input.scope_qualifier = "Leaked /home/brittonr/secret path".to_string();
        let verdict = evaluate_rsi_campaign(&input, &RsiGatePolicy::default()).expect("eval");
        let err = render_plain_english_report(&input, &verdict)
            .expect_err("must reject host-local path");
        assert!(err.contains("/home/"));
    }
}
