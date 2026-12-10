use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut root = PathBuf::from(".");
    let mut out = PathBuf::from("scratch/doc-audit/out");
    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("--root needs a directory");
                    return ExitCode::from(2);
                }
                root = PathBuf::from(&args[i]);
            }
            "--out" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("--out needs a directory");
                    return ExitCode::from(2);
                }
                out = PathBuf::from(&args[i]);
            }
            "-h" | "--help" => {
                println!(
                    "doc-link-check --root <repo> --out <dir>\n\n\
                     Checks relative links and anchors in .md and .html files.\n\
                     Exit 0 means the scan finished. Problem counts are in the summary."
                );
                return ExitCode::from(0);
            }
            other => {
                eprintln!("unknown argument: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let report = doc_link_check::check_root(&root);
    if let Err(e) = doc_link_check::write_reports(&report, &out) {
        eprintln!("could not write the report: {e}");
        return ExitCode::from(1);
    }
    print!("{}", doc_link_check::render_summary(&report));
    ExitCode::from(0)
}
