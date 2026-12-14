//! Full-screen shop board TUI (Step 1) — ratatui + command line (Grok Build CLI feel).
//! SEAM-STEP2 / SEAM-STEP3: see shop::store assign/status comments.

mod app;
mod ui;

use crate::log::Res;
use app::App;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io::{self, stdout};
use std::path::Path;
use std::time::Duration;

pub fn run(root: &Path) -> Res<()> {
    let mut app = App::open(root)?;
    enable_raw_mode().map_err(|e| e.to_string())?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen).map_err(|e| e.to_string())?;
    let backend = CrosstermBackend::new(out);
    let mut terminal = Terminal::new(backend).map_err(|e| e.to_string())?;

    let result = loop_ui(&mut terminal, &mut app);

    disable_raw_mode().ok();
    execute!(terminal.backend_mut(), LeaveAlternateScreen).ok();
    terminal.show_cursor().ok();
    result
}

fn loop_ui(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Res<()> {
    loop {
        terminal
            .draw(|f| ui::draw(f, app))
            .map_err(|e| e.to_string())?;
        if !event::poll(Duration::from_millis(200)).map_err(|e| e.to_string())? {
            continue;
        }
        if let Event::Key(key) = event::read().map_err(|e| e.to_string())? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                app.quit = true;
            } else {
                app.on_key(key.code);
            }
        }
        if app.quit {
            break;
        }
    }
    Ok(())
}

/// Non-interactive PLAY walk for captures / CI (no alternate screen).
pub fn demo_play(root: &Path) -> Res<String> {
    let mut app = App::open(root)?;
    let mut out = String::new();
    macro_rules! step {
        ($title:expr, $cmd:expr) => {{
            out.push_str(&format!("\n=== {} ===\n", $title));
            out.push_str(&format!("workstation> {}\n", $cmd));
            let msg = app.run_line($cmd);
            out.push_str(&msg);
            out.push('\n');
            out.push_str(&app.board_text());
            out.push('\n');
        }};
    }
    out.push_str("workstation board (Step 1 demo — PLAY.md)\n");
    out.push_str(&app.board_text());
    step!("1. new task", "new Hash the return file for smoke");
    step!("2. see level card", "show t0001");
    step!("3. assign (label only)", "assign t0001 script");
    step!("4. block", "block t0001 verify failed locally");
    step!("5. close", "close t0001");
    step!("6. levels sheet", "level");
    out.push_str("\n=== ledger (tail) ===\n");
    out.push_str(&app.ledger_tail(12));
    out.push_str("\n=== files ===\n");
    out.push_str(&format!("shop dir: {}\n", app.shop.root.display()));
    out.push_str(&format!("rules:    {}\n", app.shop.rules_path().display()));
    out.push_str(&format!("ledger:   {}\n", app.shop.ledger_path().display()));
    Ok(out)
}
