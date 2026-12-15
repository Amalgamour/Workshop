use chrono::Utc;
use clap::{Parser, Subcommand};
use redraft::check::run_check;
use redraft::note::{format_open_block, NoteKind};
use redraft::passage::{
    append_note_to_passage, inject_passage_markers, parse_document, strike_note_in_file, word_count,
};
use redraft::project::{Project, RedraftState};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "redraft", version, about = "Redraft cycle CLI")]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create .redraft/project.toml in the current folder (assumption: not in core sample table; used for local setup).
    Init {
        #[arg(long)]
        name: String,
    },
    /// Write draft-NN.md with passage markers from a source file (assumption RD-A1: bootstrap prose without markers).
    Seed {
        #[arg(long)]
        draft: String,
        #[arg(long)]
        from: PathBuf,
    },
    Start {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
    },
    Note {
        #[arg(long)]
        id: String,
        #[arg(long)]
        passage: String,
        #[arg(long)]
        kind: String,
        #[arg(long)]
        words: String,
        #[arg(long, default_value = "02")]
        draft: String,
    },
    List {
        #[arg(long)]
        open: bool,
        #[arg(long, default_value = "02")]
        draft: String,
    },
    Strike {
        id: String,
        #[arg(long)]
        by: String,
        #[arg(long, default_value = "02")]
        draft: String,
    },
    Reread {
        #[arg(long)]
        draft: String,
    },
    Check {
        #[arg(long)]
        base: String,
        #[arg(long)]
        draft: String,
    },
    Status,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("redraft: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let project = Project::discover()?;
    match cli.cmd {
        Commands::Init { name } => cmd_init(&project, &name),
        Commands::Seed { draft, from } => cmd_seed(&project, &draft, &from),
        Commands::Start { from, to } => cmd_start(&project, &from, &to),
        Commands::Note {
            id,
            passage,
            kind,
            words,
            draft,
        } => cmd_note(&project, &draft, &id, &passage, &kind, &words),
        Commands::List { open, draft } => cmd_list(&project, &draft, open),
        Commands::Strike { id, by, draft } => cmd_strike(&project, &draft, &id, &by),
        Commands::Reread { draft } => cmd_reread(&project, &draft),
        Commands::Check { base, draft } => cmd_check(&project, &base, &draft),
        Commands::Status => cmd_status(&project),
    }
}

fn cmd_init(project: &Project, name: &str) -> Result<(), String> {
    project.ensure_layout(name)?;
    project.emit(&format!("redraft: project: {name}"));
    project.emit("redraft: initialized .redraft/project.toml");
    Ok(())
}

fn cmd_seed(project: &Project, draft: &str, from: &PathBuf) -> Result<(), String> {
    project.ensure_layout("redraft-project")?;
    let raw = fs::read_to_string(from).map_err(|e| e.to_string())?;
    let marked = if raw.contains("redraft:passage") {
        raw
    } else {
        inject_passage_markers(&raw)
    };
    let path = project.draft_path(draft);
    fs::write(&path, &marked).map_err(|e| e.to_string())?;
    let n = parse_document(&marked).len();
    project.emit(&format!(
        "redraft: seeded draft-{draft}.md from {} ({n} passages)",
        from.display()
    ));
    Ok(())
}

fn cmd_start(project: &Project, from: &str, to: &str) -> Result<(), String> {
    project.ensure_layout(project.load_meta().unwrap_or_else(|_| redraft::project::ProjectMeta {
        name: "redraft-project".into(),
    }).name.as_str())?;
    let src = project.draft_path(from);
    let dst = project.draft_path(to);
    if !src.is_file() {
        return Err(format!(
            "missing {} — use `redraft seed --draft {from} --from <file>` first (assumption RD-A1)",
            src.display()
        ));
    }
    let body = fs::read_to_string(&src).map_err(|e| e.to_string())?;
    fs::write(&dst, &body).map_err(|e| e.to_string())?;
    let src_hash = sha256_hex(&body);
    let copied = fs::read_to_string(&dst).map_err(|e| e.to_string())?;
    let dst_hash = sha256_hex(&copied);
    let passages = parse_document(&body).len();
    let words = word_count(&body);
    project.emit(&format!(
        "redraft: copied draft-{from}.md -> draft-{to}.md ({passages} passages, {words} words)"
    ));
    if src_hash == dst_hash {
        project.emit("redraft: copy verify OK (hash match)");
    } else {
        return Err("copy verify FAILED (hash mismatch)".into());
    }
    project.emit("redraft: ready for notes. Next: redraft note …");
    Ok(())
}

fn cmd_note(
    project: &Project,
    draft: &str,
    id: &str,
    passage: &str,
    kind: &str,
    words: &str,
) -> Result<(), String> {
    let kind = NoteKind::parse(kind).ok_or_else(|| format!("unknown kind: {kind}"))?;
    let path = project.draft_path(draft);
    let mut text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    if text.contains(&format!("NOTE {id}")) {
        return Err(format!("note {id} already exists"));
    }
    if !parse_document(&text).iter().any(|p| p.id == passage) {
        return Err(format!("no passage {passage} in draft-{draft}.md"));
    }
    let block = format_open_block(id, kind, "Director", words);
    text = append_note_to_passage(&text, passage, &block).ok_or("could not insert note")?;
    fs::write(&path, text).map_err(|e| e.to_string())?;
    project.emit(&format!(
        "redraft: appended NOTE {id} at passage {passage} in draft-{draft}.md"
    ));
    let open = project.count_open_notes(draft)?;
    project.emit(&format!("redraft: open_notes={open}"));
    Ok(())
}

fn cmd_list(project: &Project, draft: &str, open_only: bool) -> Result<(), String> {
    if !open_only {
        return Err("only --open is supported".into());
    }
    let path = project.draft_path(draft);
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    for p in parse_document(&text) {
        for note in &p.notes {
            if matches!(note.state, redraft::note::NoteState::Open) {
                let preview = note.words.chars().take(60).collect::<String>();
                println!(
                    "{} | {} | {:<8} | \"{}\"",
                    note.id, p.id, note.kind, preview
                );
                project.log_line(&format!("{} | {} | {}", note.id, p.id, note.kind));
            }
        }
    }
    Ok(())
}

fn cmd_strike(project: &Project, draft: &str, id: &str, by: &str) -> Result<(), String> {
    let path = project.draft_path(draft);
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let when = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let struck = format!("STRUCK {when} | integrator={by}");
    let updated = strike_note_in_file(&text, id, &struck)
        .ok_or_else(|| format!("note {id} not found or not OPEN"))?;
    fs::write(&path, updated).map_err(|e| e.to_string())?;
    project.emit(&format!("redraft: {id} STRUCK {when}"));
    let open = project.count_open_notes(draft)?;
    project.emit(&format!("redraft: open_notes={open}"));
    Ok(())
}

fn cmd_reread(project: &Project, draft: &str) -> Result<(), String> {
    let path = project.draft_path(draft);
    if !path.is_file() {
        return Err(format!("missing draft-{draft}.md"));
    }
    project.emit(&format!("redraft: reread pass started for draft-{draft}.md"));
    project.emit("redraft: add notes with redraft note … if needed");
    project.emit("redraft: logged to .ws/redraft/session.log");
    Ok(())
}

fn cmd_check(project: &Project, base: &str, draft: &str) -> Result<(), String> {
    let base_path = project.draft_path(base);
    let draft_path = project.draft_path(draft);
    let base_text = fs::read_to_string(&base_path).map_err(|e| e.to_string())?;
    let draft_text = fs::read_to_string(&draft_path).map_err(|e| e.to_string())?;
    let base_name = format!("draft-{base}.md");
    let draft_name = format!("draft-{draft}.md");
    let report = run_check(&base_text, &draft_text, &base_name, &draft_name);
    project.emit(&format!("redraft-check: base={base_name} draft={draft_name}"));
    let n = report.findings.len() as u32;
    if report.pass() {
        project.emit(&format!("redraft-check: RESULT PASS ({n} findings)"));
    } else {
        project.emit(&format!("redraft-check: RESULT FAIL ({n} findings)"));
        for f in &report.findings {
            for line in &f.detail {
                println!("{line}");
                project.log_line(line);
            }
            println!();
        }
    }
    let (lost, open, unasked, orphan) = report.summary_counts();
    let sum = format!("SUMMARY: lost={lost} open={open} unasked={unasked} orphan_strike={orphan}");
    println!("{sum}");
    project.log_line(&sum);
    let mut state = project.load_state();
    state.last_check = Some(redraft::project::LastCheck {
        result: if report.pass() { "PASS".into() } else { "FAIL".into() },
        findings: n,
    });
    project.save_state(&state)?;
    if !report.pass() {
        std::process::exit(2);
    }
    Ok(())
}

fn cmd_status(project: &Project) -> Result<(), String> {
    let meta = project
        .load_meta()
        .unwrap_or(redraft::project::ProjectMeta {
            name: "redraft-project".into(),
        });
    let drafts = project.draft_numbers_present().join(" ");
    let draft = project
        .draft_numbers_present()
        .last()
        .cloned()
        .unwrap_or_else(|| "02".into());
    let open = project.count_open_notes(&draft).unwrap_or(0);
    let state = project.load_state();
    let last = state
        .last_check
        .map(|c| format!("{} ({} findings)", c.result, c.findings))
        .unwrap_or_else(|| "never".into());
    project.emit(&format!("redraft: project: {}", meta.name));
    project.emit(&format!(
        "redraft: drafts: {drafts} | open_notes: {open} | last_check: {last}"
    ));
    Ok(())
}

fn sha256_hex(text: &str) -> String {
    let mut h = Sha256::new();
    h.update(text.as_bytes());
    format!("{:x}", h.finalize())
}