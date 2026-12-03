#![forbid(unsafe_code)]

use research_lab::mneme_ingest::IngestConfig;
use research_lab::rsi_gate::{
    assert_publication_hygiene, evaluate_rsi_campaign, parse_rsi_campaign_json, seal_verdict_json,
    verify_verdict_receipt_seal, RsiGatePolicy,
};
use research_lab::rsi_publish::{
    render_plain_english_report, render_vault_note_adoc, run_gate_rsi_campaign,
    GateRsiCampaignOptions,
};
use research_lab::{run_reconcile, ReconcileOptions};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_usage() {
    eprintln!(
        "research-lab — Cross-Vault Reconciliation, Hypothesis Discovery & RSI Statistical Governance Engine\n\n\
         USAGE:\n\
           research-lab reconcile --rsi-lab <DIR> --onix-root <DIR> --out <NEW_DIR> [OPTIONS]\n\
           research-lab gate-rsi-campaign --input <RECEIPT.json> --out <NEW_DIR> [OPTIONS]\n\
           research-lab render-rsi-report --input <RECEIPT.json> [--format markdown|asciidoc] [OPTIONS]\n\
           research-lab verify-rsi-receipt --receipt <GATE_VERDICT.json>\n\n\
         RECONCILE OPTIONS:\n\
           --mneme-vault <DIR>         Live read-only Mneme vault queried via real `mneme` CLI\n\
           --mneme-workspace <DIR>     Backwards-compatible alias for --mneme-vault\n\
           --mneme-scope <SCOPE>       Optional Mneme scope override (default: discovered scopes or project:rsi-lab)\n\
           --mneme-at <RFC3339>        Optional deterministic timestamp for Mneme belief/conflict queries\n\
           --mneme-snapshot <FILE>     Optional pre-captured `mneme workspace snapshot` JSON\n\
           --offline                   Hermetic zero-dep offline mode (skip live `mneme` CLI subprocess calls)\n\
           --cairn-changes-out <DIR>   Optional directory to emit top Cairn hypothesis proposals\n\
           --max-cairn-proposals <N>   Max Cairn proposals to emit (default: 4)\n\
           --no-org-catalog            Exclude unmeasured org repo capability catalog entries\n\
           --enable-experiment         Explicit opt-in flag (accepted for protocol parity)\n\n\
         GATE-RSI-CAMPAIGN OPTIONS:\n\
           --input <FILE>              Aggregate-only sealed RSI campaign receipt JSON\n\
           --out <NEW_DIR>             Fresh output directory for gate_verdict.json, plain_english_report.md, vault_note.adoc, COMPLETE\n\
           --max-p <F64>               Max one-sided exact McNemar p-value for EVAL_CONFIRM contrasts (default: 0.05)\n\
           --lockbox-max-p <F64>       Max one-sided exact McNemar p-value for blind lockbox contrast (default: 0.05)\n\
           --print-verdict-only        Print only the canonical verdict string to stdout (for Lattice condition nodes)\n\n\
         RENDER-RSI-REPORT OPTIONS:\n\
           --input <FILE>              Aggregate-only sealed RSI campaign receipt JSON\n\
           --format <markdown|asciidoc> Output format to print to stdout (default: markdown)\n\
           --out-md <FILE>             Optional path to write plain_english_report.md\n\
           --out-adoc <FILE>           Optional path to write vault_note.adoc\n\n\
         VERIFY-RSI-RECEIPT OPTIONS:\n\
           --receipt <FILE>            Path to sealed gate_verdict.json to verify SHA-256 & hygiene\n\n\
         GENERAL:\n\
           -h, --help                  Show this help\n\
           -V, --version               Show version"
    );
}

fn run_reconcile_cmd(args: &[String]) -> ExitCode {
    let mut rsi_lab_dir: Option<PathBuf> = None;
    let mut onix_root_dir: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut mneme_workspace_dir: Option<PathBuf> = None;
    let mut mneme_snapshot_file: Option<PathBuf> = None;
    let mut mneme_scope: Option<String> = None;
    let mut mneme_at: Option<String> = None;
    let mut offline = false;
    let mut cairn_changes_out: Option<PathBuf> = None;
    let mut max_cairn_proposals: usize = 4;
    let mut include_org_catalog = true;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--rsi-lab" => {
                i += 1;
                rsi_lab_dir = args.get(i).map(PathBuf::from);
            }
            "--onix-root" => {
                i += 1;
                onix_root_dir = args.get(i).map(PathBuf::from);
            }
            "--out" => {
                i += 1;
                out_dir = args.get(i).map(PathBuf::from);
            }
            "--mneme-vault" | "--mneme-workspace" => {
                i += 1;
                mneme_workspace_dir = args.get(i).map(PathBuf::from);
            }
            "--mneme-scope" => {
                i += 1;
                mneme_scope = args.get(i).cloned();
            }
            "--mneme-at" => {
                i += 1;
                mneme_at = args.get(i).cloned();
            }
            "--mneme-snapshot" => {
                i += 1;
                mneme_snapshot_file = args.get(i).map(PathBuf::from);
            }
            "--offline" => {
                offline = true;
            }
            "--cairn-changes-out" => {
                i += 1;
                cairn_changes_out = args.get(i).map(PathBuf::from);
            }
            "--max-cairn-proposals" => {
                i += 1;
                if let Some(val) = args.get(i) {
                    match val.parse::<usize>() {
                        Ok(n) => max_cairn_proposals = n,
                        Err(_) => {
                            eprintln!("error: invalid --max-cairn-proposals value `{val}`");
                            return ExitCode::FAILURE;
                        }
                    }
                }
            }
            "--no-org-catalog" => {
                include_org_catalog = false;
            }
            "--enable-experiment" => {}
            "-h" | "--help" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("error: unexpected argument `{other}`");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let (Some(rsi_lab_dir), Some(onix_root_dir), Some(out_dir)) =
        (rsi_lab_dir, onix_root_dir, out_dir)
    else {
        eprintln!("error: --rsi-lab, --onix-root, and --out are all required");
        print_usage();
        return ExitCode::FAILURE;
    };

    let opts = ReconcileOptions {
        ingest: IngestConfig {
            rsi_lab_dir,
            onix_root_dir,
            mneme_workspace_dir,
            mneme_snapshot_file,
            mneme_scope,
            mneme_at,
            mneme_bin: None,
            offline,
            include_org_catalog,
        },
        out_dir,
        cairn_changes_out,
        max_cairn_proposals,
    };

    match run_reconcile(&opts) {
        Ok(summary) => {
            println!("reconcile: COMPLETE");
            println!(
                "  vault_notes={} sibling_evidence={}",
                summary.vault_notes_count, summary.sibling_evidence_count
            );
            println!(
                "  mneme_bridge: live_cli={} beliefs={} conflicts={} corroborations={} extraction_candidates={}",
                summary.mneme_live_cli_active,
                summary.mneme_beliefs_count,
                summary.mneme_conflicts_count,
                summary.mneme_corroborations_count,
                summary.mneme_extraction_candidates_count
            );
            println!(
                "  datalog: edb={} idb={} total={} strata={} iters={}",
                summary.edb_facts,
                summary.idb_facts_derived,
                summary.total_facts,
                summary.datalog_strata,
                summary.datalog_iterations
            );
            println!(
                "  findings: active_claims={} contradictions={} resolved_supersessions={} retracted_transitive={} stale_beliefs={} failure_bridges={} novel_hypotheses={}",
                summary.active_claims_count,
                summary.contradictions_count,
                summary.resolved_supersessions_count,
                summary.retracted_transitive_count,
                summary.stale_beliefs_count,
                summary.failure_bridges_count,
                summary.novel_hypotheses_count
            );
            println!(
                "  egglog: eclasses={} enodes={} iters={} clean_fixpoint={} extracted_hybrids={}",
                summary.egraph_eclasses,
                summary.egraph_enodes,
                summary.egraph_iterations,
                summary.egraph_saturated_cleanly,
                summary.top_hybrids.len()
            );
            for a in &summary.artifacts {
                println!(
                    "  artifact: {} ({} bytes, sha256={})",
                    a.file, a.bytes, a.sha256
                );
            }
            if !summary.cairn_proposals_created.is_empty() {
                println!(
                    "  cairn_proposals: {}",
                    summary.cairn_proposals_created.join(", ")
                );
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn parse_policy_f64(flag: &str, raw: Option<&String>) -> Result<f64, String> {
    let val = raw.ok_or_else(|| format!("missing value for {flag}"))?;
    let parsed: f64 = val
        .parse()
        .map_err(|_| format!("invalid float `{val}` for {flag}"))?;
    if !parsed.is_finite() || parsed <= 0.0 || parsed > 1.0 {
        return Err(format!("{flag} must be finite in (0.0, 1.0]; got {parsed}"));
    }
    Ok(parsed)
}

fn run_gate_rsi_campaign_cmd(args: &[String]) -> ExitCode {
    let mut input_path: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut policy = RsiGatePolicy::default();
    let mut print_verdict_only = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--input" => {
                i += 1;
                input_path = args.get(i).map(PathBuf::from);
            }
            "--out" => {
                i += 1;
                out_dir = args.get(i).map(PathBuf::from);
            }
            "--max-p" => {
                i += 1;
                match parse_policy_f64("--max-p", args.get(i)) {
                    Ok(v) => policy.max_mcnemar_p1 = v,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--lockbox-max-p" => {
                i += 1;
                match parse_policy_f64("--lockbox-max-p", args.get(i)) {
                    Ok(v) => policy.max_lockbox_mcnemar_p1 = v,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--print-verdict-only" => {
                print_verdict_only = true;
            }
            "--enable-experiment" => {}
            "-h" | "--help" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("error: unexpected argument `{other}`");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let (Some(input_path), Some(out_dir)) = (input_path, out_dir) else {
        eprintln!("error: --input and --out are required for gate-rsi-campaign");
        return ExitCode::FAILURE;
    };

    let opts = GateRsiCampaignOptions {
        input_path,
        out_dir,
        policy,
    };

    match run_gate_rsi_campaign(&opts) {
        Ok(summary) => {
            if print_verdict_only {
                println!("{}", summary.verdict.verdict.as_str());
            } else {
                println!("gate-rsi-campaign: {}", summary.verdict.verdict.as_str());
                println!("  receipt_sha256={}", summary.receipt_sha256);
                println!("  complete_written={}", summary.complete_written);
                println!(
                    "  pipeline_valid={} alpha_budget_valid={} dev_calibration_valid={} oof_36_zero_loss={} causal_inheritance={} external_lockbox_confirmed={}",
                    summary.verdict.pipeline_valid,
                    summary.verdict.alpha_budget_valid,
                    summary.verdict.dev_calibration_valid,
                    summary.verdict.oof_36_zero_loss_verified,
                    summary.verdict.causal_inheritance_verified,
                    summary.verdict.external_lockbox_confirmed
                );
                println!("  failures={}", summary.verdict.failures.len());
                for f in &summary.verdict.failures {
                    println!("    [{}] {}: {}", f.severity.as_str(), f.code.as_str(), f.detail);
                }
                for a in &summary.artifacts {
                    println!(
                        "  artifact: {} ({} bytes, sha256={})",
                        a.file, a.bytes, a.sha256
                    );
                }
            }
            ExitCode::from(summary.verdict.verdict.exit_code())
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RenderFormat {
    Markdown,
    Asciidoc,
}

fn run_render_rsi_report_cmd(args: &[String]) -> ExitCode {
    let mut input_path: Option<PathBuf> = None;
    let mut format = RenderFormat::Markdown;
    let mut out_md: Option<PathBuf> = None;
    let mut out_adoc: Option<PathBuf> = None;
    let mut policy = RsiGatePolicy::default();

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--input" => {
                i += 1;
                input_path = args.get(i).map(PathBuf::from);
            }
            "--format" => {
                i += 1;
                match args.get(i).map(String::as_str) {
                    Some("markdown") | Some("md") => format = RenderFormat::Markdown,
                    Some("asciidoc") | Some("adoc") => format = RenderFormat::Asciidoc,
                    other => {
                        eprintln!("error: invalid --format `{}` (expected markdown or asciidoc)", other.unwrap_or(""));
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--out-md" => {
                i += 1;
                out_md = args.get(i).map(PathBuf::from);
            }
            "--out-adoc" => {
                i += 1;
                out_adoc = args.get(i).map(PathBuf::from);
            }
            "--max-p" => {
                i += 1;
                match parse_policy_f64("--max-p", args.get(i)) {
                    Ok(v) => policy.max_mcnemar_p1 = v,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--lockbox-max-p" => {
                i += 1;
                match parse_policy_f64("--lockbox-max-p", args.get(i)) {
                    Ok(v) => policy.max_lockbox_mcnemar_p1 = v,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--enable-experiment" => {}
            "-h" | "--help" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("error: unexpected argument `{other}`");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let Some(input_path) = input_path else {
        eprintln!("error: --input is required for render-rsi-report");
        return ExitCode::FAILURE;
    };

    let raw = match fs::read_to_string(&input_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: failed reading input receipt: {e}");
            return ExitCode::FAILURE;
        }
    };
    let input = match parse_rsi_campaign_json(&raw) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let verdict = match evaluate_rsi_campaign(&input, &policy) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let (_, receipt_sha) = match seal_verdict_json(&verdict) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let md = match render_plain_english_report(&input, &verdict) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let adoc = match render_vault_note_adoc(&input, &verdict, &receipt_sha) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    if let Some(md_path) = out_md {
        if let Err(e) = fs::write(&md_path, md.as_bytes()) {
            eprintln!("error: failed writing markdown report: {e}");
            return ExitCode::FAILURE;
        }
    }
    if let Some(adoc_path) = out_adoc {
        if let Err(e) = fs::write(&adoc_path, adoc.as_bytes()) {
            eprintln!("error: failed writing asciidoc vault note: {e}");
            return ExitCode::FAILURE;
        }
    }

    match format {
        RenderFormat::Markdown => print!("{md}"),
        RenderFormat::Asciidoc => print!("{adoc}"),
    }
    ExitCode::SUCCESS
}

fn run_verify_rsi_receipt_cmd(args: &[String]) -> ExitCode {
    let mut receipt_path: Option<PathBuf> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--receipt" => {
                i += 1;
                receipt_path = args.get(i).map(PathBuf::from);
            }
            "-h" | "--help" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("error: unexpected argument `{other}`");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let Some(receipt_path) = receipt_path else {
        eprintln!("error: --receipt is required for verify-rsi-receipt");
        return ExitCode::FAILURE;
    };

    let raw = match fs::read_to_string(&receipt_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: failed reading receipt: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = assert_publication_hygiene(&raw, "gate_verdict.json") {
        eprintln!("error: hygiene check failed: {e}");
        return ExitCode::FAILURE;
    }
    match verify_verdict_receipt_seal(&raw) {
        Ok(true) => {
            println!("verify-rsi-receipt: OK");
            ExitCode::SUCCESS
        }
        Ok(false) => {
            eprintln!("error: receipt SHA-256 seal mismatch (tampered or unsealed)");
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" || args[0] == "help" {
        print_usage();
        return ExitCode::SUCCESS;
    }
    if args[0] == "-V" || args[0] == "--version" {
        println!("research-lab {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    match args[0].as_str() {
        "reconcile" => run_reconcile_cmd(&args[1..]),
        "gate-rsi-campaign" => run_gate_rsi_campaign_cmd(&args[1..]),
        "render-rsi-report" => run_render_rsi_report_cmd(&args[1..]),
        "verify-rsi-receipt" => run_verify_rsi_receipt_cmd(&args[1..]),
        other => {
            eprintln!("error: unknown subcommand `{other}`");
            print_usage();
            ExitCode::FAILURE
        }
    }
}
