#![forbid(unsafe_code)]

use research_lab::mneme_ingest::IngestConfig;
use research_lab::{run_reconcile, ReconcileOptions};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_usage() {
    eprintln!(
        "research-lab — Autonomous Cross-Vault Reconciliation & Hypothesis Discovery Engine\n\n\
         USAGE:\n\
           research-lab reconcile --rsi-lab <DIR> --onix-root <DIR> --out <NEW_DIR> [OPTIONS]\n\n\
         OPTIONS:\n\
           --mneme-vault <DIR>         Live read-only Mneme vault queried via real `mneme` CLI\n\
           --mneme-workspace <DIR>     Backwards-compatible alias for --mneme-vault\n\
           --mneme-scope <SCOPE>       Optional Mneme scope override (default: discovered scopes or project:rsi-lab)\n\
           --mneme-at <RFC3339>        Optional deterministic timestamp for Mneme belief/conflict queries\n\
           --mneme-snapshot <FILE>     Optional pre-captured `mneme workspace snapshot` JSON\n\
           --offline                   Hermetic zero-dep offline mode (skip live `mneme` CLI subprocess calls)\n\
           --cairn-changes-out <DIR>   Optional directory to emit top Cairn hypothesis proposals\n\
           --max-cairn-proposals <N>   Max Cairn proposals to emit (default: 4)\n\
           --no-org-catalog            Exclude unmeasured org repo capability catalog entries\n\
           --enable-experiment         Explicit opt-in flag (accepted for protocol parity)\n\
           -h, --help                  Show this help\n\
           -V, --version               Show version"
    );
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

    if args[0] != "reconcile" {
        eprintln!("error: unknown subcommand `{}`", args[0]);
        print_usage();
        return ExitCode::FAILURE;
    }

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

    let mut i = 1usize;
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
