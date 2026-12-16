//! Full-screen help for the workstation session (t944u / WS-D10).
//! Printed as plain stdout so a ~120x30 Windows console can scroll it.
//! Never clipped into a small pane.

pub const HELP: &str = r#"workstation — guided TUI session (t918u / t939u / t944u)
========================================================
Person and model use the SAME commands. Everything prints as plain text.
Type a command at the workstation> prompt, then Enter.

Who you are
-----------
  Every action is prefixed with [name/role].
  Sign-in happens when the session starts (yes/no).
  who                 show current actor and role

See the work (board = real pack items, not a second list)
--------------------------------------------------------
  show board          page / pass / items (wNN) and status
  show pack           pack title, goals, done-when, grant
  show links          paths: pack, .ws/, outbox, face 05
  show job <wNN>      one item: why, goal, done-when, level card
  answers             answers filed so far this session
  levels              level sheet in plain words
  levels --list-kinds kind codes (file only; page 1801 not seated)

Director views + actions (Codex 10.1–10.7, 10.12; gate log / JSON CLI SoT)
------------------------------------------------------------------------
  director            overview: project, workers, packs, open decisions, limits
  show projects       active project + workers (same overview)
  show workers        worker identities, state, capabilities, needs_human
  show assignment [ID]  inspect gate assignment (or list)
  show questions      worker questions (open / escalated / answered)
  show returns        returned work dispositions
  show decisions      open and resolved Director decisions
  pause project <why> pause the entire project (Director; 10.6)
  resume project <why> resume the entire project (Director; 10.6)
  priority <id> <level> change pack priority (Director; 10.7)
  (usage: "not wired (Director ruling Dec 16)"; paid limit deferred; cost ledger totals)

Do the work (core loop)
-----------------------
  walk                run the grammar walk on this pack (claim→work→return)
  work <wNN>          work one item (same walk path, focused)
  return              remind how returns are filed (outbox + face 05)
  request <kind>      kinds: need | blocked | gap | face
  report              remind report fields: attempted, verdict, body
  check <page> <NN>   checker pass (shows actor; uses real check cmd)
  signoff <page> <NN> --outcome … [--cards …]
  close <page> <NN>   prime close (shows who acted; framing — not blocked)

Stop / leave
------------
  stop                pause; session saved under .ws/sessions/
  quit | exit | q     leave the session

Help
----
  help | ? | h        this full text (scroll the console if needed)

Accepted forms (refusals name one of these)
------------------------------------------
  show job w01
  work w01
  request blocked
  walk
  stop

Notes
-----
  - Item ids are wNN under page / 05.NN (t944u). No t0001 board-only ids.
  - Pass state lives in the Workshop log / face 05, not a shop/ folder (WS-D6).
  - Framing only (t813u): no locks or guards. Actor is always shown.
  - Grammar walk remains available as: workstation walk
"#;
