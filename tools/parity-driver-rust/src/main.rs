//! DNA Calc — BloodCell Edition: Compiled Rust Reference Oracle Driver.
//!
//! Links `$DNACALC_ROOT` crates strictly read-only (built into `BloodCell/target/rust-oracle/`)
//! and evaluates all 5 Excel/Rust oracle corpora plus exports canonical `ModelRoot` JSONL snapshots.

mod batch;
mod captures;
mod export_model;
mod wire;
mod witnesses;
mod x87;

use batch::IntelProcessorMode;
use captures::CaptureCrate;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
parity-driver-rust — DNA Calc Rust reference oracle & ModelRoot JSONL exporter

USAGE:
  parity-driver-rust <SUBCOMMAND> [OPTIONS]

SUBCOMMANDS:
  x87           Evaluate all 252 rows of x87_excel_ground_truth.tsv (Processor::Amd)
  arm-batch     Evaluate all 224 rows of tools/arm-batch/questions.tsv (Processor::Amd)
  intel-batch   Evaluate all 558 rows of tools/intel-batch/questions.tsv
                  --processor amd|intel|both   (default: both)
  witnesses     Evaluate all 288 crates/calc-func/tests/witnesses/*.json (41,030 rows, Processor::Amd)
                  --file <NAME>                (optional single witness file, e.g. SUM or SUM.json)
                  --limit <N>                  (optional row cap; default: all rows)
  captures      Evaluate .capture.json corpora on a 256 MB stack (Processor::Amd)
                  --crate func|fml|engine|all  (default: all)
                  --filter <SUBSTR>            (optional relative path substring filter)
  export-model  Export canonical ModelRoot JSONL snapshot(s) from .xlsx / fn4 captures
                  --capture <PATH>             (single .capture.json file)
                  --out <PATH>                 (output JSONL path; default: stdout for --capture)
                  --crate func|fml|engine|all  (batch export/verify every capture in crate)
                  --out-dir <DIR>              (output directory for batch --crate export)

COMMON OPTIONS:
  --dnacalc-root <PATH>   Path to read-only DnaCalc repo (default: $DNACALC_ROOT or ../DnaCalc)
  --emit-jsonl <PATH>     Emit canonical WireRecord JSONL stream ('-' for stdout)
  --summary-json <PATH>   Write structured JSON summary to PATH
  -h, --help              Show this help message
";

fn default_dnacalc_root() -> PathBuf {
    if let Ok(val) = std::env::var("DNACALC_ROOT") {
        if !val.trim().is_empty() {
            return PathBuf::from(val);
        }
    }
    PathBuf::from("../DnaCalc")
}

fn parse_crate(val: &str) -> Result<CaptureCrate, String> {
    match val {
        "func" | "calc-func" => Ok(CaptureCrate::Func),
        "fml" | "calc-fml" => Ok(CaptureCrate::Fml),
        "engine" | "calc-engine" => Ok(CaptureCrate::Engine),
        "all" => Ok(CaptureCrate::All),
        other => Err(format!(
            "invalid --crate {other:?}; expected func|fml|engine|all"
        )),
    }
}

fn parse_processor_mode(val: &str) -> Result<IntelProcessorMode, String> {
    match val {
        "amd" | "Amd" => Ok(IntelProcessorMode::Amd),
        "intel" | "Intel" => Ok(IntelProcessorMode::Intel),
        "both" | "Both" => Ok(IntelProcessorMode::Both),
        other => Err(format!(
            "invalid --processor {other:?}; expected amd|intel|both"
        )),
    }
}

fn take_arg(args: &[String], idx: &mut usize, flag: &str) -> Result<String, String> {
    *idx += 1;
    args.get(*idx)
        .cloned()
        .ok_or_else(|| format!("missing value for {flag}"))
}

fn run_on_deep_stack<F>(f: F) -> Result<bool, String>
where
    F: FnOnce() -> Result<bool, String> + Send + 'static,
{
    calc_host::use_deep_stack_evaluation();
    let handle = std::thread::Builder::new()
        .name("parity-deep-eval".to_owned())
        .stack_size(256 * 1024 * 1024)
        .spawn(f)
        .map_err(|e| format!("spawn 256MB eval thread: {e}"))?;
    handle
        .join()
        .map_err(|_| "deep-eval worker thread panicked".to_owned())?
}

fn run_cli() -> Result<bool, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        print!("{USAGE}");
        return Ok(true);
    }

    let subcmd = args[0].as_str();
    let mut dnacalc_root = default_dnacalc_root();
    let mut emit_jsonl: Option<PathBuf> = None;
    let mut summary_json: Option<PathBuf> = None;
    let mut processor = IntelProcessorMode::Both;
    let mut file_filter: Option<String> = None;
    let mut limit: Option<usize> = None;
    let mut crate_sel: Option<CaptureCrate> = None;
    let mut capture_filter: Option<String> = None;
    let mut capture_path: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(true);
            }
            "--dnacalc-root" => {
                dnacalc_root = PathBuf::from(take_arg(&args, &mut i, "--dnacalc-root")?);
            }
            "--emit-jsonl" => {
                emit_jsonl = Some(PathBuf::from(take_arg(&args, &mut i, "--emit-jsonl")?));
            }
            "--summary-json" => {
                summary_json = Some(PathBuf::from(take_arg(&args, &mut i, "--summary-json")?));
            }
            "--processor" => {
                let v = take_arg(&args, &mut i, "--processor")?;
                processor = parse_processor_mode(&v)?;
            }
            "--file" => {
                file_filter = Some(take_arg(&args, &mut i, "--file")?);
            }
            "--limit" => {
                let v = take_arg(&args, &mut i, "--limit")?;
                limit = Some(
                    v.parse::<usize>()
                        .map_err(|e| format!("invalid --limit {v:?}: {e}"))?,
                );
            }
            "--crate" => {
                let v = take_arg(&args, &mut i, "--crate")?;
                crate_sel = Some(parse_crate(&v)?);
            }
            "--filter" => {
                capture_filter = Some(take_arg(&args, &mut i, "--filter")?);
            }
            "--capture" => {
                capture_path = Some(PathBuf::from(take_arg(&args, &mut i, "--capture")?));
            }
            "--out" => {
                out_path = Some(PathBuf::from(take_arg(&args, &mut i, "--out")?));
            }
            "--out-dir" => {
                out_dir = Some(PathBuf::from(take_arg(&args, &mut i, "--out-dir")?));
            }
            other => {
                return Err(format!("unknown argument {other:?} (try --help)"));
            }
        }
        i += 1;
    }

    if !dnacalc_root.is_dir() {
        return Err(format!(
            "dnacalc-root does not exist or is not a directory: {}",
            dnacalc_root.display()
        ));
    }

    match subcmd {
        "x87" => x87::run(&dnacalc_root, emit_jsonl.as_deref(), summary_json.as_deref()),
        "arm-batch" => batch::run_arm(&dnacalc_root, emit_jsonl.as_deref(), summary_json.as_deref()),
        "intel-batch" => batch::run_intel(
            &dnacalc_root,
            processor,
            emit_jsonl.as_deref(),
            summary_json.as_deref(),
        ),
        "witnesses" => witnesses::run(
            &dnacalc_root,
            file_filter.as_deref(),
            limit,
            emit_jsonl.as_deref(),
            summary_json.as_deref(),
        ),
        "captures" => {
            let sel = crate_sel.unwrap_or(CaptureCrate::All);
            run_on_deep_stack(move || {
                captures::run(
                    &dnacalc_root,
                    sel,
                    capture_filter.as_deref(),
                    emit_jsonl.as_deref(),
                    summary_json.as_deref(),
                )
            })
        }
        "export-model" => {
            if let Some(cap) = capture_path {
                run_on_deep_stack(move || {
                    export_model::run_single(
                        &dnacalc_root,
                        &cap,
                        out_path.as_deref(),
                        summary_json.as_deref(),
                    )
                })
            } else if let Some(sel) = crate_sel {
                run_on_deep_stack(move || {
                    export_model::run_crate(
                        &dnacalc_root,
                        sel,
                        out_dir.as_deref(),
                        summary_json.as_deref(),
                    )
                })
            } else {
                Err("export-model requires either --capture <PATH> or --crate func|fml|engine|all"
                    .to_owned())
            }
        }
        other => Err(format!("unknown subcommand {other:?} (try --help)")),
    }
}

fn main() -> ExitCode {
    match run_cli() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}
