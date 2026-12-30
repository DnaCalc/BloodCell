//! DNA Calc — BloodCell Edition: Compiled Rust Reference Oracle Driver.
//!
//! Links `$DNACALC_ROOT` crates strictly read-only (built into `BloodCell/target/rust-oracle/`)
//! and evaluates all 5 Excel/Rust oracle corpora plus exports canonical `ModelRoot` JSONL snapshots.

mod batch;
mod bench_engine;
mod c2_common;
mod c2_doc;
mod c2_doc_model;
mod c2_ovba;
mod c2_xml;
mod captures;
mod eval_dag;
mod eval_fml;
mod export_model;
mod parse;
mod wire;
mod witnesses;
mod x87;

use batch::IntelProcessorMode;
use bench_engine::{BenchWorkload, parse_workload};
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
  parse         Lex & parse formulas via calc_fml::syntax and emit canonical JSONL
                  --input <PATH>               (input JSONL or --plain file; default: stdin)
                  --plain                      (read one raw formula per line instead of JSONL)
                  --include-lex                (also emit raw lex_tokens array per formula)
                  --out <PATH>                 (output JSONL path; default: stdout)
                  --limit <N>                  (optional max formula count)
                  --captures                   (alias for parse-captures)
  parse-captures Lex & parse all formulas from $DNACALC_ROOT .capture.json files
                  --crate func|fml|engine|all  (default: all)
                  --filter <SUBSTR>            (optional relative path substring filter)
                  --dedup                      (emit each distinct formula string once)
                  --include-lex                (also emit raw lex_tokens array per formula)
                  --out <PATH>                 (output JSONL path; default: stdout)
                  --limit <N>                  (optional max formula count)
  eval-fml      Evaluate arbitrary JSONL formula cases via calc_fml and emit WireVal JSONL
                  --input <PATH>               (input JSONL path or '-'; default: stdin)
                  --out <PATH>                 (output JSONL path or '-'; default: stdout)
                  --limit <N>                  (optional max case count)
  eval-dag      Evaluate synthetic DAG JSONL scenarios via calc_engine and emit WireVal JSONL
                  --input <PATH>               (input JSONL path or '-'; default: stdin)
                  --out <PATH>                 (output JSONL path or '-'; default: stdout)
                  --threads <N>                (optional engine worker thread count)
                  --limit <N>                  (optional max scenario count)
  bench-engine  Run ENGINE_INVARIANTS.md scale benchmarks B1/B2/B3 in live Rust calc_engine
                  --workload <b1|b2|b3|all>    (benchmark workload; default: all)
                  --threads <N>                (optional engine worker thread count)
                  --timing                     (emit per-phase wall timings on stderr only)
  ovba-check    Exercise calcvba-ovba (write_project, compress/decompress, CFB, hostile-CFB, live fixtures)
                  --out <PATH>                 (output canonical JSONL path; default: stdout)
  xml-dump      Run calc_xml XmlReader & RibbonDocument over calc-doc XML/rels/office_ui fixtures + probes
                  --out <PATH>                 (output canonical JSONL path; default: stdout)
  doc-model-batch Decode/encode 4 golden batch JSONs + number-formats-by-number.tsv + dup-key probes
                  --out <PATH>                 (output canonical JSONL path; default: stdout)
  doc-open      Open & load all 120 workbook fixtures + encrypted password/negative probes
                  --formats <CSV>              (default: xlsx,xlsm,xlsb,xls,xlam)
                  --out <PATH>                 (output canonical JSONL path; default: stdout)
  doc-roundtrip Open -> prepare_save -> write -> re-open & re-load round-trippable fixtures
                  --formats <CSV>              (default: xlsx,xlsm,xlsb)
                  --out <PATH>                 (output canonical JSONL path; default: stdout)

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
    let mut input_path: Option<PathBuf> = None;
    let mut plain = false;
    let mut include_lex = false;
    let mut use_captures = false;
    let mut dedup = false;
    let mut workload: Option<BenchWorkload> = None;
    let mut threads: Option<usize> = None;
    let mut timing = false;
    let mut formats: Option<String> = None;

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
            "--input" => {
                input_path = Some(PathBuf::from(take_arg(&args, &mut i, "--input")?));
            }
            "--plain" => {
                plain = true;
            }
            "--include-lex" => {
                include_lex = true;
            }
            "--captures" => {
                use_captures = true;
            }
            "--dedup" => {
                dedup = true;
            }
            "--workload" => {
                let v = take_arg(&args, &mut i, "--workload")?;
                workload = Some(parse_workload(&v)?);
            }
            "--threads" => {
                let v = take_arg(&args, &mut i, "--threads")?;
                let n = v
                    .parse::<usize>()
                    .map_err(|e| format!("invalid --threads {v:?}: {e}"))?;
                if n == 0 {
                    return Err("--threads must be >= 1".to_owned());
                }
                threads = Some(n);
            }
            "--timing" => {
                timing = true;
            }
            "--formats" => {
                formats = Some(take_arg(&args, &mut i, "--formats")?);
            }
            other => {
                return Err(format!("unknown argument {other:?} (try --help)"));
            }
        }
        i += 1;
    }

    let needs_dnacalc_root =
        !matches!(subcmd, "parse" | "eval-fml" | "eval-dag" | "bench-engine") || use_captures;
    if needs_dnacalc_root && !dnacalc_root.is_dir() {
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
        "parse" => {
            let effective_out = out_path.as_deref().or(emit_jsonl.as_deref());
            if use_captures {
                let sel = crate_sel.unwrap_or(CaptureCrate::All);
                parse::run_captures(
                    &dnacalc_root,
                    sel,
                    capture_filter.as_deref(),
                    limit,
                    dedup,
                    include_lex,
                    effective_out,
                    summary_json.as_deref(),
                )
            } else {
                parse::run_stream(
                    input_path.as_deref(),
                    plain,
                    include_lex,
                    limit,
                    effective_out,
                    summary_json.as_deref(),
                )
            }
        }
        "parse-captures" => {
            let effective_out = out_path.as_deref().or(emit_jsonl.as_deref());
            let sel = crate_sel.unwrap_or(CaptureCrate::All);
            parse::run_captures(
                &dnacalc_root,
                sel,
                capture_filter.as_deref(),
                limit,
                dedup,
                include_lex,
                effective_out,
                summary_json.as_deref(),
            )
        }
        "eval-fml" => {
            let effective_out = out_path.or(emit_jsonl);
            run_on_deep_stack(move || {
                eval_fml::run(
                    input_path.as_deref(),
                    effective_out.as_deref(),
                    limit,
                    summary_json.as_deref(),
                )
            })
        }
        "eval-dag" => {
            let effective_out = out_path.or(emit_jsonl);
            run_on_deep_stack(move || {
                eval_dag::run(
                    input_path.as_deref(),
                    effective_out.as_deref(),
                    threads,
                    limit,
                    summary_json.as_deref(),
                )
            })
        }
        "bench-engine" => {
            let wl = workload.unwrap_or(BenchWorkload::All);
            run_on_deep_stack(move || bench_engine::run(wl, threads, timing))
        }
        "ovba-check" => {
            let effective_out = out_path.as_deref().or(emit_jsonl.as_deref());
            c2_ovba::run(&dnacalc_root, effective_out, summary_json.as_deref())
        }
        "xml-dump" => {
            let effective_out = out_path.as_deref().or(emit_jsonl.as_deref());
            c2_xml::run(&dnacalc_root, effective_out, summary_json.as_deref())
        }
        "doc-model-batch" => {
            let effective_out = out_path.as_deref().or(emit_jsonl.as_deref());
            c2_doc_model::run(&dnacalc_root, effective_out, summary_json.as_deref())
        }
        "doc-open" => {
            let effective_out = out_path.as_deref().or(emit_jsonl.as_deref());
            c2_doc::run_open(
                &dnacalc_root,
                formats.as_deref(),
                effective_out,
                summary_json.as_deref(),
            )
        }
        "doc-roundtrip" => {
            let effective_out = out_path.as_deref().or(emit_jsonl.as_deref());
            c2_doc::run_roundtrip(
                &dnacalc_root,
                formats.as_deref(),
                effective_out,
                summary_json.as_deref(),
            )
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
