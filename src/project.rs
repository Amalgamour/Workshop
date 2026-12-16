//! Bootstrap a project book in an empty folder (`workstation init` / `ws init`).

use crate::cmd;
use crate::log::Res;
use crate::chars::check_text;
use crate::Args;
use serde_json::json;
use std::fs;
use std::path::Path;

const BOOK_VERSION: u32 = 1;

/// First page address for plain counter mode (Workshop DD.SS.BB.PPPP only with `--workshop`).
fn plain_addr(n: u64) -> String {
    format!("p{n:06}")
}

/// Workshop-mode address: user band, page field from counter starting at 1001.
fn workshop_addr(n: u64) -> Res<String> {
    let page: u16 = 1000_u16
        .checked_add(n as u16)
        .ok_or("refused: page counter overflow in workshop mode")?;
    Ok(format!("10.10.10.{page:04}"))
}

pub fn init(root: &Path, a: &Args, who: &str) -> Res<()> {
    let book_path = root.join(".ws/book.json");
    if book_path.exists() {
        return Err("refused: this folder already has a book (.ws/book.json exists)".into());
    }
    let workshop = a.flag("workshop").is_some();
    let project_name = a.req("project-name")?;
    check_text(project_name, "project-name")?;
    let person = a.req("person")?;
    check_text(person, "person")?;
    if who != person {
        return Err("refused: the person starts their own book (--as must match --person)".into());
    }
    let prime = a.flag("prime").filter(|s| !s.is_empty()).unwrap_or(person);
    check_text(prime, "prime")?;
    let title = a
        .flag("title")
        .filter(|s| !s.is_empty())
        .unwrap_or("First page");
    check_text(title, "title")?;
    let grant = a.flag("grant").filter(|s| !s.is_empty()).unwrap_or(".");
    check_text(grant, "grant")?;

    fs::create_dir_all(root.join(".ws")).map_err(|e| e.to_string())?;
    fs::create_dir_all(root.join("pages")).map_err(|e| e.to_string())?;

    let next_index: u64 = 1;
    let addr = if workshop {
        let a = workshop_addr(next_index)?;
        crate::addr::check_work(&a)?;
        a
    } else {
        plain_addr(next_index)
    };

    let mut flags = std::collections::BTreeMap::from([
        ("person".into(), person.to_string()),
        ("title".into(), title.to_string()),
        ("prime".into(), prime.to_string()),
        ("grant".into(), grant.to_string()),
        ("grant-ref".into(), "ws-init".into()),
        ("as".into(), who.to_string()),
    ]);
    if !workshop {
        flags.insert("system".into(), String::new());
        flags.insert("system-ref".into(), "ws-init".into());
    }
    let page_args = Args::from_parts(vec![addr.clone()], flags);

    let (dir, _lock) = cmd::init_page(root, &page_args, who)?;
    crate::render::write_after_append(&crate::page::Page::load(&dir)?)?;

    let book = json!({
        "version": BOOK_VERSION,
        "project_name": project_name,
        "director": person,
        "address_mode": if workshop { "workshop" } else { "plain" },
        "next_page_index": next_index + 1,
        "first_page": addr,
    });
    fs::write(&book_path, serde_json::to_string_pretty(&book).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;

    let session_cfg = json!({
        "project_name": project_name,
        "director": person,
        "prime": prime,
    });
    fs::write(
        root.join(".ws/config.json"),
        serde_json::to_string_pretty(&session_cfg).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    println!(
        "book initialized for project \"{}\" (mode: {}). First page: {} — run verify on that page when you change the log.",
        project_name,
        if workshop { "workshop" } else { "plain" },
        addr
    );
    Ok(())
}