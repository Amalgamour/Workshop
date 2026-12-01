# DRAFT — Core sign-in: test plan (rev 2)

**DRAFT. Not seated. Not run.** Phase 1 of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (WO).
These tests prove the design **once it is built**. Nothing here has been run, because nothing is built.
Every timing number is an **ESTIMATE** until a later phase measures it.
Design: `DESIGN.md` (rev 2). Rulings: Workshop Core Design v15, cited as CD Dn.

**Rev 2 (2026-12-01):**
- Everything runs locally on Matthew's PC (CD D11, D16).
- Identity is a declared name checked against the registries, with no keys (CD D44).
- The secret-grep test is replaced by a registry and revoke test (CD D22, D31).
- The visibility test now checks that models never see addresses (CD D40, D43).
- The cloud handoff waits for the VPS.

Why this file exists: axiom 9. The builder of the clerk must not be its judge. A checker who didn't build it runs these, and until the guardian exists that is the basic checker (CD D33).

---

## 0. Setup for every test

- The clerk runs on WHITE01 and listens on `127.0.0.1:<PORT>` only. Use a **test copy** of the store, never the real one.
- **Registrations:**
  - Test desk `90`, shelf `90.99`, book `90.99.01`.
  - Test band `1200`, with its stage page `1201` and slots `1202`–`1297`.
  - Builders `t-builder-a` and `t-builder-b` (level worker) and `t-lead` (level lead).
  - Each builder is on the book's `0010` and the band's `1200`.
  - `t-outsider` is on the book's `0010` only.
- **wf:** a test wf page on a scratch branch (never `returns`, `packs` or `prima/build`), with one packed pass. UNKNOWN which branch; Prima names it in the build pack.
- **Requests:** each carries `"as": "<name>"` (honor system) and a fresh request id, unless the test says "same id".

Windows (PowerShell 5.1):

```powershell
$H = "http://127.0.0.1:<PORT>"
function Invoke-Clock($path, $body) { $body | curl.exe -s -X POST "$H$path" -H "Content-Type: application/json" --data-binary "@-" }
```

Linux or Git Bash on the same PC:

```bash
H="http://127.0.0.1:<PORT>"
clock() { curl -s -X POST "$H$1" -H "Content-Type: application/json" --data-binary @- ; }
```

Endpoint names follow DESIGN.md §6–§7, and the build may rename them. If it does, the test steps change with them, but the pass lines don't.

---

## T1. Assign on a clear clock

- **Steps:** as `t-lead`, read the board (clock seq N). Then assign pass `1202.05.01` to `t-builder-a` with clock seq N. Then read the board again.
- **Pass:**
  - The reply is ok, with a fencing number.
  - The board shows `t-builder-a` assigned at seq N+1, with tail still `pack` and no warnings.
  - The entry's actor is `t-lead` and its time is the clerk's time.

## T2. Each conflict

| Conflict | Setup | Pass |
|---|---|---|
| C0 | assign to `t-outsider`, who isn't on band `1200` | refused, naming C0; nothing written |
| C0 | revoke `t-builder-b` at desk `90`, then assign to it in book `90.99.01` | refused, naming C0 (CD D31) |
| C1 | `a` has an open session on `1202.05.01`; assign `1203.05.01` to `a` | written, with warning C1 |
| C2 | assign `1202.05.01` to `a`, then again to `b` | written, with C2 |
| C3 | the wf test page shows the pass claimed by `b`; assign it to `a` | written, with C3 |
| C4 | assign a pass that is closed in wf | written, with C4 |
| C5 | two passes whose wf grants overlap | written, with C5 |
| C6 | `a` and `b` report the same folder | warning C6 on the board |
| C7 | `a` reports a wf hash not on the known list | warning C7 |
| C8 | `a` sends no heartbeat for the test stale time (2 minutes) | warning C8 |
| C9 | resend a request id with a different body | refused, naming C9 |

- **Fail:** a C0 or C9 row that writes anything, a warn row whose warning is missing from the entry, or any C1–C8 row that refuses (CD D44).

## T3. Two leads at once

- **Steps:** two lead shells both read the same seq N, then both assign the same pass to different builders, started together. Repeat 50 times.

```powershell
$j1 = Start-Job { param($H,$b) $b | curl.exe -s -X POST "$H/assign" -H "Content-Type: application/json" --data-binary "@-" } -ArgumentList $H,$body1
$j2 = Start-Job { param($H,$b) $b | curl.exe -s -X POST "$H/assign" -H "Content-Type: application/json" --data-binary "@-" } -ArgumentList $H,$body2
Receive-Job $j1,$j2 -Wait
```

- **Pass (all 50 runs):**
  - Exactly one assignment is written.
  - The other reply is "clock moved; read again".
  - Fencing numbers rise with no gaps or repeats.

## T4. A stale clock record must not release a wf claim

- **Steps:**
  1. `a` is assigned, punches in, and runs `wf claim` on the test page.
  2. `a` goes silent past the stale time.
  3. The lead cancels `a`'s assignment, with a why.
  4. The lead assigns the pass to `b`.
  5. Read the wf test page log.
- **Pass:**
  - The board shows "silent since T", then cancelled.
  - The wf log has no new entry from steps 2–4, and `a` still holds the claim.
  - Step 4 warns C3.

## T5. Handoff on one PC

This is the local form of WO §2.6 and §6 test 6. The cloud form waits for the VPS (CD D16). No SHA is relayed by anyone, and no page file is copied.

- **Steps:**
  1. `t-lead` assigns the pass to `t-builder-a`.
  2. In a separate shell, `a` punches in, pauses, and punches in again.
  3. `a` does the work, then files the wf claim and return on the test page.
  4. `a` sends a return report, then punches out with a pause.
  5. In a browser on the same PC, the lead opens the board and clicks the return link.
- **Measures:**
  - **D1:** the time from the punch-in reply to the session showing on the board.
  - **D2:** the time from the wf return reaching origin to the pass showing **ready for check**.
- **Pass:**
  - The board shows two sessions (`06.NN` and `06.NN+1`).
  - The tails run `pack`, `open`, `return`.
  - The link opens the return file at the exact commit in the wf entry.
  - D1 ≤ 5 s and D2 ≤ 2 min with polling (ESTIMATE targets). Only measured numbers may be called "live".

## T6. Retries

- **Steps:**
  - Send each write twice with the same request id: punch-in, heartbeat, punch-out, return report and assign.
  - Send a punch-in with a new id while a session is already open.
  - Stop the clerk after it writes but before it replies, restart it, and retry.
- **Pass:** each pair gives one entry and the same reply. The new-id punch-in returns the open session. The session count doesn't change.

## T7. Returns: delayed, mismatched, failed

| Case | Setup | Pass |
|---|---|---|
| Delayed | report, then file the wf return 10 minutes later | shows "waiting", then ready for check within D2 |
| Never | report, with no wf return | stays return reported; after 24 hours (ESTIMATE) shows "reported, not found since T" |
| Branch or commit differs | report X, while wf names Y | "mismatch" naming the field, and no move |
| Other actor | wf return filed by another name, with no proxy record | "mismatch: actor" |
| Failed return (CD D28) | wf return whose body says the MVP wasn't met | matches like any return and moves to ready for check; the view shows the body |
| Commit only | push a commit, with no report and no return | "commit seen on branch, no return"; nothing moves |

## T8. Registry and revoke reach (CD D17, D22, D31)

- **Steps:**
  1. Register `t-builder-b` on book `0010` but not band `1200`, then punch in on a `12NN` pass.
  2. Add `b` to `1200`, then punch in again.
  3. Revoke `b` at desk `90.00.00.0010`, then punch in on a pass in book `90.99.01`.
- **Pass:** step 1 is refused (C0), step 2 is accepted, and step 3 is refused (C0). The revoke entry names who revoked, when and why. Nothing is deleted.

## T9. Who sees what (CD D40, D42, D43)

- **Steps:** open one pass as `t-builder-a` (worker), as a power user, and as the director.
- **Pass:**
  - The worker's view shows page number and title, plus content, but no SeqAddr anywhere: not in text, links or the page source.
  - The power user and director can see the address.
  - Folder, machine and git author are shown only to power user and above, each marked `reported`.

## T10. Restart, sleep, restore

- **Steps:**
  1. With one open session, restart the clerk.
  2. Sleep the PC, then wake it.
  3. Restore the last backup copy into a fresh store.
- **Pass:**
  - After steps 1 and 2, the session is still open, and a `host-start` entry names the gap.
  - After step 3, a `restore` entry names the backup time, the hash chain verifies end to end, and the board says later entries are missing.

---

## Report shape

One file per run. For each test, record the build commit, Windows or Git Bash, each pass line with **measured** numbers, and every failure with its output. Run the suite in PowerShell and in Git Bash on WHITE01. Linux runs come with the VPS.

## UNKNOWN

1. The test wf page and branch (Prima names them at build).
2. The proxy record shape (T7, "Other actor").
