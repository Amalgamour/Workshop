# WF source map checker report

Date: 10 Dec 2026. Checker branch: `firesale/wf-map-check-2026-12-10`.

Document checked: `docs/journal/firesale-2026-12-10/wf-map/WF-SOURCE-MAP.md` on `firesale/wf-source-map-2026-12-10` at `3d201190`.

Source verified at: `cursor/wf-work-session-2026-12-09` at `180d292a` (line numbers below are from that tree).

Method: read `WF-SOURCE-MAP.md` findings; `git show 180d292a:<path>` for `wf` sources; `rg` for call sites; fetched `origin/firesale/wf-hostile-2026-12-10` for `docs/journal/firesale-2026-12-10/wf-hostile/REPORT.md`.

No `wf` source was edited. No locks were added.

## Map notes vs source

### 1. Blank `templates:` records version 5; comment says 4

**Confirmed.**

- `src/cmd.rs` lines 446–449 (comment): “A plain draft records \`"4"\`…”
- `src/cmd.rs` lines 451–453 (`pack_templates`): empty `templates` field returns `Ok("5".to_string())`.
- `src/build.rs` `write_pack_file` (map cites line 545 on this base): the build-draft file has no `templates:` line, so pack uses the blank default above.

Related stale comment (same theme, not the `pack_templates` block): `src/cmd.rs` line 893 in `parse_return` says “A plain draft packs as 4…” while the blank default in `pack_templates` is 5.

### 2. Template 4 closing note drops the “what did you learn” answer

**Confirmed.**

- `src/work.rs` lines 1043–1047 (`note_questions`): asks `learned` (“What did you learn? > ”).
- `src/work.rs` lines 667–687 (`note_as_job`): stores the answer in `WhyJob.why` from `note["learned"]`; `did` is only doing / stopped / next.
- `src/work.rs` lines 331–342 (note item, non–version-5 branch): return job line is `format!("done - {}", job.did)` — `job.why` (learned) is not written.
- `src/work.rs` line 308: `ver5` is true only when pack `templates` is exactly `"5"`.

Template 5 note path (lines 335–338) includes `why:` from `job.why`, so learned text is kept there.

### 3. Some functions / fields are unused (as named in the map)

**Confirmed** for the three items the map highlights in phase 5:

| Item | Location | Evidence at `180d292a` |
|---|---|---|
| `WorkItem.size` never read | `src/work_item.rs` line 24 (`pub size: String`) | `git grep '\.size'` on `src/` at this commit: no read of the field; `src/build.rs` line 575 still writes `size:` into pack lines. Hostile report notes release warning on this field. |
| `draft_reason` not called by commands | `src/why_first.rs` line 139 | Only references: definition and unit test `draft_reason_is_optional` at lines 208–212 in the same file. |
| `refuse_outside_set` never called | `src/page_set.rs` line 137 | Sole match in the repo at this commit is the definition. `must_may_prime_work` (`src/page_set.rs` line 112) is what commands use. |

The map’s “some functions are unused” wording is accurate for these; it does not claim every dead-code item in the crate.

### 4. `wf help` omits `assign-set`, `init-blank`, `override-decline`

**Confirmed.**

- `src/lib.rs` `HELP` (starts line 28): no lines for `assign-set`, `init-blank`, or `override-decline` (only `init-page`, not `init-blank`).
- Same file, commands exist: `init-blank` early branch line 191; match arms `assign-set` line 296, `override-decline` line 303.

## Overlap: source map vs hostile report

Fetched branch: `firesale/wf-hostile-2026-12-10`. Report path: `docs/journal/firesale-2026-12-10/wf-hostile/REPORT.md`.

Both documents were built from `cursor/wf-work-session-2026-12-09` without changing `wf` source. They complement each other: the map is a locator and static audit; hostile is behavioral defects and repro scripts.

**Direct overlap**

- **`WorkItem.size` unused:** Hostile SUMMARY (release build warning); map phase 5 dead-code list. Same fact, different audience.
- **Role / name not tied to the log:** Map states `wf build` / `wf work` check role characters but do not match log roles (`src/build.rs` / `src/work.rs`, map walk-through). Hostile defect 8 (blank worker name accepted) and note that empty role on `wf build` is accepted — extends the map’s hardening bullet (“name you type is what the log stores”).
- **`.wf-lock`:** Map describes create-new, 5s wait, empty file (`src/lib.rs` `Lock`). Hostile “What still works” includes planted lock with no process — same mechanism, empirical confirmation.
- **`wf build` path inputs:** Map documents `ask_overview` / may-touch grant checks at pack time. Hostile defects 3 (`may touch: docs/../../`), 4 (absolute repo path), 6 (bad repo `..` leaves stuck draft) are runtime failures those checks do not prevent; not duplicated as findings in the map’s “Findings” list but aligned with map hardening / build walk-through.
- **HOWTO loop / template 5 from build:** Map practice run (blank draft → template 5). Hostile HOWTO loop passes; hostile does not re-litigate template default 4 vs 5.

**Hostile-only (no matching map finding section)**

- Job file `../` or absolute paths write outside repo (defect 1).
- `file-exists` reading outside returned tree (defect 2).
- Corrupt session JSON strands claim (defect 5).
- Builder vs checker ASCII case (defect 7).
- `wf show --full` raw ESC (defect 9).
- `wf check` exit 0 on fail verdict (defect 10).
- Git identity / empty `GIT_AUTHOR_*` edge cases (defect 11).

**Map-only (not in hostile REPORT)**

- `pack_templates` comment vs code (default 5).
- Template 4 learned answer dropped on return line.
- `draft_reason`, `refuse_outside_set`, duplicate `book_addr`, help omissions, `override_decline` comment vs seated kind, README/AGENTS template version 2, test map gaps, change cookbook.

**Shared framing**

- Both park questions for Matthew; map has explicit template 4/5 questions. Hostile parks four questions (e.g. case-folding checker) in its tail (not fully quoted here).
- Neither adds locks; map “Hardening ideas” and hostile “for later hardening” are report-only.

## Verdict

The four earlier map notes checked here match `180d292a` as **confirmed**. Hostile and map overlap on identity/sign-in posture, `.wf-lock`, `WorkItem.size`, and `wf build` input surface; hostile adds security and loop-breaking defects the map does not list as findings.

Model: Cursor (checker)