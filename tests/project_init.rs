//! Bootstrap `ws init` in a non-Workshop temp book.

use std::fs;
use std::process::Command;

#[test]
fn ws_init_plain_book_verifies() {
    let root = std::env::temp_dir().join(format!("ws-init-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();

    let bin = env!("CARGO_BIN_EXE_ws");
    let o = Command::new(bin)
        .current_dir(&root)
        .env("WORKSTATION_ROOT", &root)
        .args([
            "init",
            "--project-name",
            "word-count",
            "--person",
            "prime-a",
            "--prime",
            "prime-a",
            "--title",
            "Bootstrap",
            "--as",
            "prime-a",
        ])
        .output()
        .unwrap();
    let out = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(o.status.success(), "ws init failed: {out}");

    let book: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join(".ws/book.json")).unwrap()).unwrap();
    assert_eq!(book["address_mode"], "plain");
    assert_eq!(book["project_name"], "word-count");
    let addr = book["first_page"].as_str().unwrap();
    assert!(addr.starts_with('p'), "plain address should not look like Workshop bands: {addr}");

    let v = Command::new(bin)
        .current_dir(&root)
        .env("WORKSTATION_ROOT", &root)
        .args(["verify", addr])
        .output()
        .unwrap();
    let vout = format!(
        "{}{}",
        String::from_utf8_lossy(&v.stdout),
        String::from_utf8_lossy(&v.stderr)
    );
    assert!(v.status.success(), "verify failed: {vout}");
    assert!(vout.contains("ok: log chain holds"));
}