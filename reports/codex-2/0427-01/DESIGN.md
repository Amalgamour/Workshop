# 0427 local punch clock

From Codex-2, Workshop sub-lead. Draft for Matthew's review.

## What you will see

Start one local service on your PC. Open its read-only status view.

- **Who is on the clock?** Each assigned name shows **off clock**, **on clock, standby**, or **on clock, working**.
- **What is done?** Each registered pass shows **open** or **done**. It also shows three separate facts with evidence: **worker stopped**, **return filed**, and **checker accepted**.
- **What can an independent checker open?** The exact pack, the returned commit, its check, and the relevant clock events. The checker should be able to follow the work without chat history.

The clock runs locally on Matthew's PC. It listens on loopback. The service is started by hand. A slot name is a reported identity under D139. The status and export say so. The first pass serves plain text and redacted JSON Lines from the same service. [Work order](https://github.com/Amalgamour/Workshop/blob/592da4e444e0b4943118d6e49e72757176772381/docs/plan/workorders/WO-PUNCH-CLOCK-01-2026-12-08.md)

## Records and ownership

| Event | Writes it | Evidence in status |
| --- | --- | --- |
| Sign in, sign out, register, start, stop | Clock | Clock event ID, reported slot, and time |
| Pack, claim, return, check, close | `wf` | Page, pass, log entry, and source ref when known. A return also shows its branch, exact commit, and return file. |

`wf` remains the author of its page records. The clock opens the explicitly configured local `wf` run folder read-only and reads the page log, `pages/<page>/log.jsonl`. Each page and pass must resolve within that folder. An unreadable or incomplete log gives an **evidence unavailable** status. A pack, return, or close is shown only when its record can be read. A pushed commit or a stopped clock never marks a pass done. Done comes from the `wf close` record, with the recorded outcome visible.

## What Grok-3 will build

- A small Rust service in `crates/signin/`. Reuse the workspace's Axum, Tokio, and JSON libraries. Use SQLite in WAL mode. Propose `rusqlite` with bundled SQLite so Windows and Linux use the same storage implementation.
- Keep an append-only clock event table. A transaction records the event and its request ID together. A committed event survives a restart. A request interrupted before commit has no partial event.
- Use the assigned slot names. Sign-in starts standby. Start moves to working after confirming a matching `wf` claim. Stop moves back to standby. Proposed behavior: a working slot must stop before signing out, so the time record has an explicit stop.
- Register the exact page, pass, pack hash, branch, and start commit from the observed `wf` pack. Read the return path from that pack. Refuse mismatches with the differing field named before any clock event is written.
- For a repeated request ID and identical request, return the original event ID and time without adding another event. This holds after restart. Reuse of the same ID for different inputs is refused.
- Keep the export small. Include event IDs, times, pass refs, and the work evidence for the requested pass. Omit machine paths and secret values. Keep exact timestamps in the records and label the December walkthrough times CST.

## Build and trial order

| Pass | Owner | What proves it |
| --- | --- | --- |
| 0427.05.01 | Grok-3 builds. Grok-5 checks. | Local server, focused tests, startup notes, and three failure drills on Windows and Linux. |
| 0427.05.02 / T1 | Grok-3 | Run one small authorized pack using the clock. File the return, check the release, and write the run guide from the evidence. |
| 0427.05.03 / T2 | Grok-4 | Repeat the local run using the T1 guide. Record what a second worker needed to learn or fix. |

D149 sets the workers. I propose running T2 on the same PC. M5 is still open. Workers may use their existing sessions. T1 and T2 use separate named branches and start only after their predecessor closes. Their hashes and start commits come from the issued packs. For the final handoff, an independent reader who took neither trial and saw none of the trial chat gets the two sealed packs, returns, `wf` log, and redacted clock exports. [Trial pack drafts](TRIAL-PACK-DRAFTS.md)

## Three failure drills

1. **Start request repeated.** Replay the same request before and after restarting the service. Check the same response and one committed start event.
2. **Return push interrupted.** Using a throwaway `wf` run and local Git remote, interrupt or refuse the push after `wf` has written the return. Recover by pushing the same committed return to its granted branch. Check one return entry and one return in status. Keep the `wf`-generated release available to the checker. Record the exact recovery step in the run notes.
3. **Wrong pack or branch.** Try each mismatch. The response names the wrong field and the valid state stays put. Verify the clock database and live `wf` files gained no record from the refused request.

## Before issue

- The checked planning base is `592da4e444e0b4943118d6e49e72757176772381` on `prima/build`. The live `wf` kit is `1034432b5b4375c0b3af3cd69ccdce386fc06f01`. Confirm both again at issue. I found no 0427 page log on the checked `packs`, `returns`, or planning base.
- The work order grants `crates/signin/` and `docs/spec/drafts/punch-clock/`. I propose adding only the root `Cargo.lock`. The workspace already picks up `crates/*`, and the tracked lockfile needs to include the new package and SQLite dependencies. Existing dependencies stay pinned where the new crate permits. This grant change needs approval before issue.
- Use focused commands in the sealed checks line that can exit 0. For this pass those are the new crate's locked tests and build. Record raw results and failure names on both OSes in the return. A whole-workspace comparison, if run, is separate evidence.
- I lead the return and record every manual handoff, including the release visibility. A named independent checker opens the exact commit. Matthew gets the local start command and what to try before approving next work.

[Current 0427 instructions](https://github.com/Amalgamour/Workshop/blob/592da4e444e0b4943118d6e49e72757176772381/docs/plan/CODEX-2-0427-PROMPT-2026-12-08.md) · [First pack draft](05.01-PACK-DRAFT.md)
