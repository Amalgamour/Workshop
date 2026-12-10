//! wf show: read-only summary of one pass.

use crate::chars::escape_line;
use crate::log::Res;
use crate::page::{s, Page};
use crate::render;
use crate::cmd::why_first;
use crate::status::display_tail;

pub fn run(root: &std::path::Path, pos: &[String], full: bool) -> Res<()> {
    let addr = pos.first().ok_or("give the page address")?;
    crate::page::check_addr(addr)?;
    let nn_s = pos.get(1).ok_or("give the pass, like 05.01 or 1")?;
    let nn = crate::cmd::parse_pass(nn_s, "give the pass number, like 3 or 05.03")?;
    let dir = root.join("pages").join(addr);
    if !dir.join("log.jsonl").exists() {
        return Err(format!("no page {addr}"));
    }
    let p = Page::load(&dir)?;
    let x = p.pass(nn)?;
    let pk = x.pack.as_ref().ok_or("this pass is not packed yet")?;
    if full {
        if let Some(r) = &x.ret {
            print!("{}", s(r, "text"));
            if !s(r, "text").ends_with('\n') {
                println!();
            }
        } else {
            println!("(no return filed yet)");
        }
        return Ok(());
    }
    println!("05.{nn:02} on {}  tail: {}", addr, display_tail(&x));
    println!("goal:");
    let f01 = s(pk, "face01");
    if f01.is_empty() {
        if let Some(f) = p.faces.get("01") {
            for line in f.text.lines().take(6) {
                println!("  {line}");
            }
        }
    } else {
        for line in f01.lines().take(6) {
            println!("  {line}");
        }
    }
    if let Some(r) = &x.ret {
        if let Some(jobs) = r["jobs"].as_object() {
            println!("jobs:");
            for (k, v) in jobs {
                let raw = v.as_str().unwrap_or("");
                if let Ok(j) = why_first::parse_job(k, raw) {
                    println!(
                        "  {}: {} | why: {} | did: {}",
                        escape_line(k),
                        j.status,
                        escape_line(&j.why),
                        escape_line(&j.did)
                    );
                } else {
                    println!("  {}: {}", escape_line(k), escape_line(raw));
                }
            }
        }
        let ch = render::git_changed_text(r);
        if !ch.is_empty() {
            println!("changed: {ch}");
        }
        let proof = r.get("text")
            .and_then(|t| t.as_str())
            .and_then(|text| fields_line(text, "proof"));
        if let Some(pf) = proof {
            println!("proof: {}", escape_line(&pf));
        }
    } else {
        println!("(no return yet)");
    }
    println!("tail: {}", display_tail(&x));
    Ok(())
}

fn fields_line(text: &str, key: &str) -> Option<String> {
    text.lines()
        .find(|l| l.to_lowercase().starts_with(&format!("{key}:")))
        .map(|l| l.split_once(':').map(|(_, v)| v.trim().to_string()).unwrap_or_default())
}