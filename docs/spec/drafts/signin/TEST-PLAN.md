# DRAFT — Core sign-in: test plan

**DRAFT. Not seated. Not run.** Phase 1 of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (WO).
These tests prove the design **once it is built**. Nothing here was run, because nothing is built or hosted (WO §4).
Every "live" or timing number below is an **ESTIMATE** until a later phase measures it.
Design: `DESIGN.md`. Research: `RESEARCH.md`.

Why this file exists: axiom 9. The builder of the service must not be its judge. A checker who did not build it runs these (WO §5 step 7).

---

## 0. Setup for every test

- `HOST`: the service URL (for a test host, a staging copy, never the live clock).
- Three test slots registered by a person: `t-builder-a`, `t-builder-b`, `t-assigner`. Two assigner keys: `t-assigner-1`, `t-assigner-2`.
- Each key's secret is in an environment variable set outside the repo. The commands read the variable. **They never print it.** The checker never pastes a secret into a report.
- A test wf page on a scratch branch (never `returns`, `packs` or `prima/build`), with one packed pass. UNKNOWN which branch; Prima names it in the build pack.
- Every request carries a fresh request id unless the test says "same id".

Windows (PowerShell 5.1, `curl.exe` ships with Windows 10):

```powershell
$H = "https://<HOST>"
function Invoke-Clock($key, $path, $body) { $body | curl.exe -s -X POST "$H$path" -H "Authorization: Bearer $key" -H "Content-Type: application/json" --data-binary "@-" }
```

Linux (bash):

```bash
H="https://<HOST>"
clock() { curl -s -X POST "$H$2" -H "Authorization: Bearer $1" -H "Content-Type: application/json" --data-binary @- ; }
```

Endpoint names below are the shape from DESIGN.md §5-§6. The build may rename them. The test steps change with them; the pass lines do not.

---

## T1. Assign when the clock is clear

- **Measures:** one assign on a clear clock writes one entry.
- **Steps:**
  1. `GET /board` with `t-assigner-1`. Note `clock_seq` = N.
  2. `POST /assign` `{request_id: r1, slot: t-builder-a, page, pass, clock_seq: N, mode: refuse}`.
  3. `GET /board`.
- **Pass:** reply is ok with a fencing number; board shows `t-builder-a` card `assigned` at clock seq N+1; no warnings; the entry's `actor` is `t-assigner`'s slot page and its time is server time.
- **Fail:** anything else.

## T2. Warn or refuse on each named conflict

For each conflict C0-C9 in DESIGN.md §6.3: build the state, assign once in `warn` and once in `refuse` mode.

| Conflict | How to set it up | Pass in warn mode | Pass in refuse mode |
|---|---|---|---|
| C0 | revoke `t-builder-b`'s key, assign to it | refused | refused |
| C1 | `t-builder-a` punches in on pass P1; assign P2 to it | written, warning C1 in the entry | nothing written; reply names C1 |
| C2 | assign P1 to `a`; assign P1 to `b` | written with C2 | nothing written; C2 |
| C3 | wf test page shows P1 claimed by `b`; assign P1 to `a` | written with C3 | nothing written; C3 |
| C4 | assign a pass that is closed in wf | written with C4 | nothing written; C4 |
| C5 | two passes whose wf grants overlap | written with C5 | written with C5 (warn only) |
| C6 | `a` and `b` report the same folder at punch-in | warning C6 on the board | warning C6 (warn only) |
| C7 | `a` reports a wf hash not on the known list | warning C7 | warning C7 (warn only) |
| C8 | `a` sends no heartbeat for the stale time (test setting: 2 min) | warning C8 | warning C8 (warn only) |
| C9 | resend request id r1 with a different body | refused | refused |

- **Fail:** any refuse-mode row that writes an entry; any warn-mode row whose warning is missing from the entry; any C5-C8 row that refuses.

## T3. Two assigners at once

- **Measures:** check and reserve are one step under a true race.
- **Steps:** both assigners read the board (same `clock_seq` N), then both send `assign` for the **same pass** to different slots, started together. Repeat 50 times in each mode.

Windows:

```powershell
$j1 = Start-Job { param($H,$k,$b) $b | curl.exe -s -X POST "$H/assign" -H "Authorization: Bearer $k" -H "Content-Type: application/json" --data-binary "@-" } -ArgumentList $H,$env:T_ASSIGNER_1,$body1
$j2 = Start-Job { param($H,$k,$b) $b | curl.exe -s -X POST "$H/assign" -H "Authorization: Bearer $k" -H "Content-Type: application/json" --data-binary "@-" } -ArgumentList $H,$env:T_ASSIGNER_2,$body2
Receive-Job $j1,$j2 -Wait
```

Linux:

```bash
echo "$body1" | clock "$T_ASSIGNER_1" /assign & echo "$body2" | clock "$T_ASSIGNER_2" /assign & wait
```

- **Pass (all 100 runs):** exactly one assign is written. The other reply is "clock moved; read again" with the new clock seq. In warn mode, after re-reading, the second assigner's retry shows C2. Fencing numbers rise with no gaps or repeats.
- **Fail:** two cards for one pass from one round; a missing "clock moved"; a repeated fencing number.

## T4. A stale clock record must not release a wf claim

- **Steps:**
  1. `a` is assigned P1 and punches in. `a` runs `wf claim` on the test page.
  2. `a` stops sending heartbeats. Wait past the stale time.
  3. Assigner cancels `a`'s card with a why.
  4. Assign P1 to `b` (warn, then refuse).
  5. Read the wf test page log on origin.
- **Pass:** board shows `a` "silent since T", then `cancelled`. The wf log has **no new entry** from steps 2-4; `a` is still the claim holder. Step 4 warns C3 (warn) or refuses C3 (refuse). The service's own logs show no request to any git remote with write intent (the service holds no write credential for the repo; UNKNOWN if a mirror push is allowed, QUESTIONS.md Q6; if it is, it must not touch `pages/`).
- **Fail:** any wf entry written, any claim released, or `b` shown as the holder.

## T5. Complete handoff (the hosting test)

The test WO §2.6 and §6 test 6 ask for. A cloud builder and a lead on Matthew's PC. No SHA is relayed by anyone. No page files are copied.

- **Who:** a cloud builder slot (Cursor VM, or the Linux box) and a lead on WHITE01.
- **Steps:**
  1. Assigner assigns pass P to the cloud slot.
  2. Cloud builder punches in (server time T_in).
  3. Cloud builder punches out with `pause` (T_out1). Then punches in again.
  4. Cloud builder does the work, runs `wf claim` and `wf return ... --push` on the test page.
  5. Cloud builder sends `return-report` (T_rep).
  6. Cloud builder punches out with `pause`, why "returned". (Not `stop`: stop is for giving up. This step checks that a return and a punch-out are separate acts.)
  7. On WHITE01, the lead opens the board in a browser. No chat message, SHA or file is passed from the cloud side.
  8. The lead clicks the card's return link.
- **Measures:**
  - D1 = time from the punch-in reply (step 2) to the session showing on the lead's board. Read by refreshing every 1 s and noting the first time it shows.
  - D2 = time from the wf return being on origin (its push time from `git log -1 --format=%cI` on origin) to the card showing **ready for check**.
- **Pass:**
  - The board shows two sessions (06.NN, 06.NN+1) with server times, and the card states in order: assigned, working, paused, working, return reported, ready for check, plus the last pause.
  - The return link opens the return file **at the exact commit** in the wf return entry. The commit in the URL equals the commit in that entry.
  - D1 ≤ 5 s (ESTIMATE target). D2 ≤ 2 min with polling, ≤ 15 s with a webhook (ESTIMATE targets). The measured numbers go in the report; only measured numbers may be called "live".
- **Fail:** a needed SHA or file passed by hand; a link to a branch tip instead of a commit; a missing or extra session; a state out of order.

## T6. Retries and duplicates

- **Steps:** send each write twice with the **same** request id: punch-in, heartbeat, punch-out, return-report, assign. Then send a punch-in for the same pass with a **new** request id while a session is open. Then cut the network after the server writes but before the reply arrives (test switch on the test host: drop the reply), and retry.
- **Pass:** each same-id pair gives one entry and the same reply twice. The new-id punch-in returns the open session (no second interval). The dropped-reply retry gives one entry. Session count and return-report count on the card do not change from any retry.
- **Fail:** a second work interval or a second return record from any retry.

## T7. Delayed or mismatched wf return

| Case | Setup | Pass |
|---|---|---|
| Delayed | send return-report, push the wf return 10 min later | card stays `return reported` with "waiting for the wf return on origin; last looked T" and moves to ready for check within D2 after the push |
| Never | send return-report, no wf return | card stays `return reported`; never moves by itself; after 24 h (ESTIMATE) shows "reported, not found since T" |
| Branch differs | report branch X, wf return on Y | `mismatch: branch`; no move |
| Commit differs | report commit C1, wf return names C2 | `mismatch: commit`; no move |
| Pack hash differs | edit a test page so the return's `pack:` disagrees (wf itself should refuse it first; if a hand-made log line slips by, the service must catch it) | `mismatch: pack hash`; no move |
| Other actor | wf return filed by another name, no proxy record | `mismatch: actor` |
| Proxy | wf return filed by Prima with a proxy record for the slot (shape UNKNOWN) | ready for check, shown "filed by Prima as proxy" |
| Commit only | push a commit, no wf return, no report | card unchanged; "commit seen on branch, no wf return" |

- **Fail:** any move to ready for check without every field in DESIGN.md §5.5 matching.

## T8. Secrets stay out

- **Steps:** run T1-T7. Then: grep every service log, the database dump, the mirror, the board HTML and every card JSON for each test secret (the checker reads the secret into a variable and greps; never prints it).

Windows:

```powershell
Select-String -Path .\dump\* -SimpleMatch -Pattern $env:T_BUILDER_A -Quiet
```

Linux:

```bash
grep -rqF -- "$T_BUILDER_A" ./dump && echo FOUND || echo clean
```

- Also send a punch-in whose reported folder contains a secret-like string.
- **Pass:** every grep is clean (`False` / `clean`). The secret-like field is refused with "looks like a secret; not stored". Key ids appear; secrets do not.
- **Fail:** any match.

## T9. Revoke

- **Steps:** revoke `a`'s key while `a` has an open session. Send a heartbeat with the old key. Issue a new key; heartbeat with it.
- **Pass:** old key refused from the revoke time on (server time); the refusal names the key id only; the session stays open with "key revoked at T"; the new key works and its key id differs.

## T10. Host restart and restore

- **Steps:** with one open session, restart the service process; then reboot the host. Then restore the last backup to a fresh host.
- **Pass:** after restart and reboot, the session is still open; a `host-start` entry names the gap; heartbeats resume on the same session. After restore, a `restore` entry names the backup time; the hash chain verifies end to end; the board says entries after that time are missing.

## T11. Who sees what

- **Steps:** open one card as a builder slot, as Prima, and as the person.
- **Pass:** the builder view has no folder, machine, IP or git email; Prima and the person see them, each with its `reported` or `verified` mark. The mirror has none of them.

---

## Report shape

One file per run. For each test: the build commit, the host, Windows or Linux, each pass line with **measured** numbers, and every failure with its output. The full suite runs on both Windows and Linux; Linux decides on a disagreement (catch 16).

## UNKNOWN

1. The test wf page and branch (Prima, at build).
2. A switch to drop a reply on the test host (T6), or another way to force it.
3. The proxy record shape (T7, Proxy row).
4. Whether a mirror push is allowed (T4, QUESTIONS.md Q6).
