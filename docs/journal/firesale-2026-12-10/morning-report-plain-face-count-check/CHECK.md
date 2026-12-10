# Morning report plain draft — face entry count addendum check

**Checker:** Cursor (checker)  
**Draft file:** `docs/journal/firesale-2026-12-10/morning-report-plain-face-count/DRAFT.md`  
**Draft branch:** `firesale/morning-report-plain-face-count-2026-12-10`  
**Draft tip at review:** `caa628230f48d645a9f36b3053cafdd564be82f2`  
**Parent draft file:** `docs/journal/firesale-2026-12-10/morning-report-plain-first-log-date/DRAFT.md`  
**Parent draft branch:** `firesale/morning-report-plain-first-log-date-2026-12-10` @ `2aac3077771c85aaf1a3018150f3638fcfe89d2f`  
**Check branch:** `firesale/morning-report-plain-face-count-check-2026-12-10`

## Verdict: **PASS**

---

## Check 1 — Diff vs parent draft (file contents only)

Compared parent `DRAFT.md` @ `2aac3077771c85aaf1a3018150f3638fcfe89d2f` to child `DRAFT.md` @ `caa628230f48d645a9f36b3053cafdd564be82f2` with a unified diff on file contents.

| Metric | Value |
| --- | --- |
| Header | Lines 5–6: **Branch** → `firesale/morning-report-plain-face-count-2026-12-10`; **Source input** → first log date draft @ `2aac307…` |
| Body | One inserted block only: lines **858–888** (32 lines) |
| Other lines | Byte-identical to parent for all content outside header and that block |

**PASS** — Only header **Branch** / **Source input** and the new **Later results — live board pages by face entry count (trial)** section differ.

---

## Check 2 — Section placement

| Requirement | Evidence (child `DRAFT.md`) |
| --- | --- |
| Section title | Line **858**: `## Later results — live board pages by face entry count (trial)` |
| After first log date **Trial only.** | Line **856**: `**Trial only.** Not seated. Not merged.`; line **858**: new section starts after blank line **857** |
| Before book setup block | Line **890**: `---`; line **892**: `## Later results — book setup goals (note)` |
| First log date keeps **Trial only.** | Line **856** unchanged from parent (parent line **856**) |

**PASS** — The unified diff hunk begins after the first log date closing **Trial only.** line; that line is not part of the new section.

---

## Check 3 — Trial / parent / checker cites and source docs

| Pin | In draft |
| --- | --- |
| `firesale/live-board-face-count-2026-12-10` @ `5e15334790e3a1ac88b1ace9bdbce64b8cf868c2` | Lines **860**, **884** |
| `firesale/live-board-first-log-date-2026-12-10` @ `db6b549c6287ee61a82921b3df81ee7c62f40023` | Line **860** |
| `firesale/live-board-face-count-check-2026-12-10` @ `3295ae4aec93df3625a4010f3427d2f659d2f5a7` | Line **882** |

Cross-check against trial `docs/journal/firesale-2026-12-10/live-board-face-count/NOTE.md` @ `5e153347…` (parent pin, grouping table, sanity lines, **20 passed / 0 failed**, **check-face-count.mjs** **19 ok**, **check-first-log-date.mjs** **14 ok**) and checker `docs/journal/firesale-2026-12-10/live-board-face-count-check/CHECK.md` @ `3295ae4a…` (same groups, counts, sanity asserts, book columns).

Scratch on trial tip: `scratch/wm-live-board/check-face-count.mjs` `FIXTURE_GROUPS` matches draft bullet lists; `index.html` places `#face-entry-count-groups` after `#first-log-date-groups` (~L95–103); book `<th>` **Claimed by** / **Lock held by** separate (~L111–112).

**PASS**

---

## Check 4 — Fixture groups (16 pages, unreadable 0)

Draft lines **866–874**:

| Face entries | Pages (count) |
| --- | --- |
| 3 | 90.50.00.0001, 90.50.10.0403, 90.50.10.0407, 90.50.10.0408, 90.50.10.0415, 90.50.10.0704 (**6**) |
| 4 | 90.50.10.0416 (**1**) |
| 5 | 90.50.10.0404, 90.50.10.0426, 90.50.10.0703 (**3**) |
| 6 | 90.50.10.0419, 90.50.10.0705 (**2**) |
| 7 | 90.50.10.0423, 90.50.10.0702 (**2**) |
| 10 | 90.50.10.0424 (**1**) |
| 12 | 90.50.10.0701 (**1**) |

Matches NOTE.md table, live-board-face-count-check CHECK.md criterion 4, and `FIXTURE_GROUPS` in `check-face-count.mjs`.

**PASS**

---

## Check 5 — Disambiguation and sanity rows

| Requirement | Evidence |
| --- | --- |
| Face entry count **not** log entry count, pass count, or page step | Line **864** |
| `90.50.10.0426`: **5** face, **8** log entries | Line **876** |
| `90.50.00.0001`: **3** face, **9** log entries | Line **876** |
| Book columns **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**; claimed vs lock **separate** | Line **878** |
| Run counts: `run-checks.mjs` **20 passed, 0 failed**; `check-face-count.mjs` **19 ok**; `check-first-log-date.mjs` **14 ok** | Line **882** |

**PASS**

---

## Check 6 — Trial only; no parked / unpark gate / Matthew owes wording in new section

| Requirement | Result |
| --- | --- |
| **Trial only.** Not seated. Not merged. | Lines **888** |
| New section does not list parked questions | Lines **858–888**: no `parked` |
| No “later work waits for Matthew to unpark” | No such sentence in new section; pre-existing line **36** unpark index metadata only (unchanged from parent) |
| No “Matthew owes verification” | No `owes` in draft; new section silent on Matthew debt |

**PASS**

---

## Check 7 — Stage 2 framing in new section

| Requirement | Evidence |
| --- | --- |
| Stage 2 = **Workshop Manager** and **four approved goals** | Line **886** |
| **Lock the door** = later **unnamed** stage, not Stage 2 | Line **886** |
| **Secured sign-in** = later work, not Stage 2 | Line **886** |

**PASS**

---

*Model: Cursor (checker)*