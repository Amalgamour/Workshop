//! Command line for the why-collector spike.
//!
//! `index` prints the derived text. `suggest` ranks pages for the typed words.
//! `web` prints the connect web. Every command rereads the pages.

use std::env;
use std::process::ExitCode;
use why_collector_spike::{derive, load_dir, suggest_text};
use why_collector_spike::plain::{render, render_hits};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(cmd) = args.next() else {
        usage();
        return ExitCode::from(2);
    };
    let Some(dir) = args.next() else {
        usage();
        return ExitCode::from(2);
    };
    let index = match load_dir(std::path::Path::new(&dir)) {
        Ok(index) => index,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::from(1);
        }
    };
    let edges = derive(&index);
    match cmd.as_str() {
        "index" => {
            if args.next().is_some() {
                usage();
                return ExitCode::from(2);
            }
            print!("{}", render(&index, &edges));
        }
        "web" => {
            if args.next().is_some() {
                usage();
                return ExitCode::from(2);
            }
            print!("{}", render(&index, &edges));
        }
        "suggest" => {
            let words: Vec<String> = args.collect();
            if words.is_empty() {
                usage();
                return ExitCode::from(2);
            }
            let hits = suggest_text(&index, &words.join(" "));
            print!("{}", render_hits(&hits));
            for finding in &index.findings {
                eprintln!("finding: {}: {}", finding.path, finding.detail);
            }
        }
        _ => {
            usage();
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

fn usage() {
    eprintln!(
        "\
usage:
  why-collector index <dir>
  why-collector suggest <dir> <words...>
  why-collector web <dir>

Reads markdown face files. Prints a derived view. Does not write the pages."
    );
}
