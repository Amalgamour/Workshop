# Review of Claude's Workshop Core Design v17

made: Tue Dec 1, 2026, about 1:25 PM EST (12:25 PM CST), by Prima's reviewer.
ordered by: Matthew, t766u (he sent the file at 12:21 PM CST). Standing order from t765u: do not let Claude's answers override decisions we have made; bring conflicts to him.
state: REVIEW ONLY. v17 is **not** applied to any master file. Status of the design stays: proposal, not seated.
updated: Tue Dec 1, 2026, about 1:59 PM EST (12:59 PM CST), by Prima: Matthew answered N-1 and N-2 on widget t766s3450 at 12:58 PM CST (1:58 PM EST). N-4 uses Prima's proposed answer (he did not ask for a single list). See "Matthew's rulings, Dec 1 12:58 PM CST".
input: Claude's file, copied to `/workspace/core-design-v17.html`, text in `/workspace/core-design-v17.txt` (line numbers below are lines in that text file, written "v17:NNN").
compared with: the v17 prompt (`docs/plan/CORE-DESIGN-v16-REVIEW-2026-12-01.md` §7, commit `1593ad08`), `DECISIONS-INDEX.md`, `docs/spec/DIRECTOR-RULINGS.md` R1–R37, `docs/spec/seqAddr.md`, `docs/checks/SIGNIN-PHASE1-RULINGS.md`, D1–D10 as recorded in `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`, and Matthew's 12:03 PM CST rulings (t765s3441).

---

## 1. Version, and what changed since v16

**This is v17**, dated 2026-12-01 (v17:7). Status line: "proposal, not seated" (v17:9). Good.

**Claude pushed no new branch.** `origin/claude-build/core-design-v16-2026-12-01` is still at `ad6ea3ee` (11:25 AM CST). `origin/claude-build/signin-core-2026-11-30` is still `37e2da7d`. No branch with "v17" exists, and `origin/prima/build` is still our `1593ad08`. The v17 body was not put on our design file. It reached us only as the file Matthew attached.

What changed v16 -> v17:
1. Every ruling is renamed **CD-D1 to CD-D58** (v16 used D1–D50). Cites of our index now read "DECISIONS-INDEX Dn" (v17:136, v17:236).
2. **CD-D51–CD-D58** are Matthew's eight 12:03 PM CST rulings, each with source "widget t765s3441, Dec 1 2026, 12:03 PM CST (1:03 PM EST)" (v17:286–298).
3. Older rows (CD-D13, D15, D16, D17, D19, D22, D27, D37, D39, D40, D43, D47, D49, D50) got a "v17:" note saying what the new ruling changed.
4. Page 0010 is gone from the "one band" table; a "face 00 | The registry" row replaced it. The band example moved to dev band 14NN (page 1403 in the view).
5. A new section "Prima's conditions (restored in v17)" holds N1, N3, N6, N12 (v17:318–323).
6. S1 and S2 are kept, each marked "Prima's proposal, pending Matthew" (v17:315–316).
7. **One thing nobody asked for:** a "Claude's design note" on an outbound tunnel, written inside the CD-D58 row (v17:299). It is not in Matthew's words, and the v17 change list does not mention it. See conflict N-1.

---

## 2. Check of every item in the v17 prompt

Key: PASS = done as asked. PARTIAL = done but something is left wrong or unclear. FAIL = not done.

### 2a. The eight rulings

| # | Ruling | Result | Notes |
|---|---|---|---|
| 1 | Addresses (CD-D51) | **PASS** | Worker sees only its assigned book; lead access decided later; clerk keeps full addresses and pins content to seq + hash; wf unchanged for now (v17:286). CD-D40 and CD-D43 carry "narrowed by CD-D51". The quote is cut to the first two sentences; the "Leads possible can..." sentence is paraphrased. Acceptable. |
| 2 | Registration (CD-D52) | **PARTIAL** | CD-D52 is right. But CD-D15 (v17:250) still says "except a new registration, which waits for Matthew's yes", and its v17 note only says the lead "may **also** register". Those two lines disagree. Matthew's words: during construction the lead has authority to do it. See N-3. |
| 3 | Page 0010 dropped (CD-D53) | **PASS** with one gap | CD-D13 and CD-D22 are marked overruled; CD-D17 and CD-D27 keep only the band half (NN00); CD-D19 kept as a placement rule pointed at face 00; NN00 called "the band's work register". Gap: v17 never says **which** face 00 holds the user list. See N-4. |
| 4 | Secret check (CD-D54) | **PASS** | One read-only check before the clerk's first write; full scan stays the guardian's job later; Q9 pattern list still needed. In the drawing (v17:86–87), in the guardian section (v17:151) and in CD-D49. |
| 5 | Keys, close, exports (CD-D55) | **PARTIAL** | Key store labelled "later" in the drawing (v17:80–81); close and publish-pack Prime-only in wf until keys exist (move table v17:231); "key hashes never in an export" is in CD-D55, CD-D56 and N1. **Left over:** the drawing still says "slot · key id" (v17:31), "checks key" (v17:39), "sessions, keys" (v17:55), and the move table still says "sign-in checks the key and slot" (v17:225). With no key store, those lines promise something that isn't there. |
| 6 | GitHub mirror kept (CD-D56) | **PASS** | CD-D47 marked overruled; mirror box back in the drawing ("redacted export a lead pulls", v17:88); no GitHub write key on the host; no key hashes in the export. |
| 7 | Updating a page (CD-D57) | **PASS** | Quote is kept; per-field locks plus tracked changes; "face 01 complete" is a tracked change of an editable field, not a silent overwrite; Prima's four-point reading of R30/R32/R34 is carried and labelled as her reading, not a rewrite. The edit rule is also in the template "Edit" part (v17:128). |
| 8 | Cloud sign-in (CD-D58) | **PARTIAL** | Matthew's words are carried, and CD-D16 is narrowed. But Claude added a tunnel design note into the ruling row. See N-1 and N-2. |

### 2b. Wording fixes

| Fix | Result | Notes |
|---|---|---|
| C1 CD- prefix, "DECISIONS-INDEX Dn" for our cites | **PASS** | CD-D1 to CD-D58 everywhere. Our cites read DECISIONS-INDEX D24 (v17:236), D35 (v17:138), D19, D58. No stray bare "D24" or "D35". |
| C5 band layout for new bands, 0400 not retrofitted, real band type | **PARTIAL** | The one-band table is now 14NN with the "new bands only, 0400 not retrofitted" line (v17:303). But the CD-D12 row text itself still says "12NN... 1200... 1297" (v17:247), with the 14NN reading only in a v17 note. Cosmetic. |
| C6 "next ideal" = next free hundred of the same band type | **PARTIAL** | Notes added to CD-D21 and CD-D26, and the table's 1499 row says it. But the CD-D21 row text still reads "1299 bridges to 1300" (v17:256), which is a different band type. Cosmetic. |
| C10 t744u + N9 as first-seat condition | **PASS** | In the two-books table (v17:109), CD-D37 (v17:272) and CD-D41. |
| C11 "Prime (the lead) closes", sub-lead never closes | **PARTIAL** | Move table (v17:231) and CD-D39 are right. CD-D50 (v17:285) still says "Lead builds packs, assigns, reviews and closes" with no "Prime" or "sub-lead never closes". |
| C13 seated 05 and climb (R22–R24) | **PASS** | Sentence is in CD-D39 (v17:274). |
| C15 proxy carries Prima's lead level | **PASS** | In CD-D50: level, "typed by Prima as proxy" mark, Matthew's message id; "never makes a new director act beyond what that message grants". |
| C16 titles lowercase, "display name" | **PASS** | In CD-D25 (v17:260). |
| C17 09 is the page log, runs on 05.NN (marked as ours) | **PASS** | In CD-D9 (v17:244). The old v5 change-list line "no 09" is still in the history list (v17:342); that is history, so fine. |

### 2c. Conditions, questions, sources, status

| Item | Result | Notes |
|---|---|---|
| S1, S2 kept as pending proposals | **PASS** | Both marked "Prima's proposal, pending Matthew" (v17:315–316). S2 now says the backup is "the only full copy"; the prompt said "the full copy". Same meaning. |
| N1 restored | **PASS** | v17:319 and the face 00 row (v17:305). |
| N3 restored | **PARTIAL** | Stated in the conditions list (v17:320) but the move table still only says "the pack goes back to Working with the checker's notes" (v17:218) and does not say the claim is re-opened for the same worker. |
| N6 restored | **PASS** | v17:321. |
| N12 restored | **PASS** | v17:322. Includes the secret check and the sign-in Q5 rule. |
| CD-D11 to CD-D50 sources marked | **PASS** | All 40 rows carry "source: unconfirmed (Matthew in chat with Claude, Nov 30–Dec 1; no message id or EST time recorded)". CD-D1–CD-D10 keep their recorded times. This is a blanket "unconfirmed", not a per-row source. That is what the prompt allowed. |
| Status "proposal, not seated" | **PASS** | v17:9. |
| Do not replace our body on Claude's branch; hand v17 back as a file | **PASS** | No new branch; v17 arrived as a file from Matthew. |

### 2d. Small things not in the prompt

- Review labels such as "(C5)", "(C6)", "(C10)", "(C11)", "(C15)", "(C16)", "(C17)" are written inside the design text (v17:244, 256, 260, 261, 272, 274, 285, 303). They point at our review file, not at anything in the design. They should come out of the design body.
- CD-D57 calls Prima "her" (v17:293). Prima is not given a gender anywhere in our records. Say "Prima's reading".

---

## 3. NEW conflicts and concerns

None of these overrides a ruling Matthew made on his own words, but N-1 and N-2 touch the 12:03 PM rulings and need him.

### N-1. The tunnel note is Claude's idea, written inside Matthew's ruling (Needs Matthew)
- Claude, v17:299 (in the CD-D58 row): "reach the PC through an outbound tunnel that runs only while testing, so no inbound port is opened. The tunnel is chosen at build time from free options."
- Ours: Matthew's ruling 8 says only: cloud must be able to sign in; first test on his PC when it is on. He did not name a tunnel. CD-D16 (still in v17) says "Nothing is opened to the internet". A tunnel does reach the internet, through a third party's relay. Budget rules (CD-D11, CD-D23: tight budget, nothing paid) and our rule that nothing is bought or signed up without him also apply. The v17 change list does not mention the note.
- **Prima's answer:** keep cloud sign-in (his ruling). Move the tunnel out of CD-D58 into its own labelled proposal (S3, "Claude's proposal, pending Matthew"). Prima's view: a tunnel used only while testing is a fair way to do it, but Matthew picks the tool, free only, and no account or card is made without his yes.

### N-2. Cloud sign-in on an honor system with no keys (Needs Matthew)
- Claude, v17 CD-D44 and CD-D55: "honor system for now", key store "later". And S1 is "a name check, not security against an attacker" (v17:315). CD-D58 (v17:299): "The name check (S1) and the read-only secret check (CD-D54) apply to every cloud request."
- Ours: Matthew's rulings 5 and 8 together. Once the PC is reachable from the cloud by any route, anyone who finds the address can type a registered name. The secret check scans text for secrets; it does not prove who is calling. Close and publish-pack are safe (still wf, Prime-only, CD-D55), but a stranger could punch in as a worker, file returns, or fill the log with junk. The log is append-only, so junk stays.
- **Prima's answer:** before cloud sign-in goes live over any route, build a thin first slice of the key store: one secret per slot, only a hash kept on the host, shown once, never in an export (N1), never in a log. The full key system stays "later". Until that slice exists, cloud sign-in stays off and the first test is local only. This is an adjustment to ruling 5 for the cloud test, so he must say yes. (Any slot secret is handled through the vault; nothing is written in a file or a message.)

### N-3. CD-D15 and CD-D52 disagree (Wording, no ruling needed)
- Claude, v17:250: "a new registration... waits for Matthew's yes" and "the lead (Prima) may also register (CD-D52)".
- Ours: Matthew, t765s3441: "during constrction lead has authority to do it."
- **Prima's answer:** strike "except a new registration, which waits for Matthew's yes" for the construction period. During construction Prima registers on her own lead authority, as her own entry (not "--as matthew", not a proxy), citing t765s3441. Each entry gives name, level (never director, CD-D50), and date. Matthew can revoke at any time. The proxy rule (N5, cited message only) stays for proxy grants. Later the automated compute process takes over.

### N-4. Which face 00, and a second list in NN00 (Small; Needs Matthew only if he wants one list)
- Claude, v17:305: "face 00 | The registry | Who may work here: people and models, with their level." No page named. And v17:306 (1400): NN00 still holds "the builders working in this band".
- Ours: R19 and R25 make face 00 a page's own registry root; R36 splits it into locked and open fields; R10 says page 0000 holds only face 00. Prima's old view (R28 note): keep 00 small, rarely rewritten. R25 also records a fingerprint on `00.counter` for each change.
- Two things are unclear: whose face 00, and whether NN00 becomes a second list.
- **Prima's answer:** the user list is open fields on face 00 of the book's page 0000 (R10, R36). Every change is tracked (CD-D57) and gets a 00.counter fingerprint (R25). Keep each entry short: name, level, since, revoked or not. NN00 stays the band's assignment list ("who works on this band"), not the authority record. The clerk checks both (S1), and a name missing from either is refused. Claude should write that in. Matthew only needs to speak if he wants a single list instead.

### N-5. A worker "sees only its book" vs "pull from the kernel" (Wording, no ruling needed)
- Claude, v17:124 and CD-D38: the template's Pull step lists "References already in the kernel, found by title." And CD-D51: a worker sees only the book it is assigned to.
- Ours: the template book is `00.00.02` on the kernel desk (CD-D2), which is not the worker's pack book. CD-D10 already says the clerk sends the face 02 table, 01 and 03 as content.
- **Prima's answer:** a worker never browses outside its book. Anything it needs from the kernel or the template book arrives as content inside the form, pinned to an exact entry (seq and hash). Claude adds that sentence to CD-D51.

---

## 4. Is v17 ready to apply?

**Closed by t767u.** Matthew adopted v17 as the design overview and said we are done updating. A v18 is not needed, per t767u. Leftover wording is listed in `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md`. Where v17 wording differs from a recorded ruling, the recorded ruling wins. v17 is not seated.

Prima's note on the 40 "unconfirmed" rows: they stay unconfirmed. Do not mark any CD-D11–CD-D50 as confirmed until Matthew says so, row by row or in one yes.

---

## 5. Apply plan (after Matthew answers and v18 arrives)

Same list as in the v16 review §5. v17 was adopted as the design overview (t767u). A v18 is not needed, per t767u. The Dec 1 rulings still win where v17 wording differs.

1. `docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`: replace the v4 body with v18 only on Matthew's yes. Keep "Prima notes" word for word. Keep the header "proposal, not seated". Store the HTML verbatim beside the v4 and v16 HTML.
2. `docs/plan/DOC-ALIGNMENT-2026-11-30.md`: add a v17/v18 section.
3. `docs/design/DECISIONS-INDEX.md`: add the CD- rulings as a separate table (they do not take D-numbers).
4. `docs/checks/SIGNIN-PHASE1-RULINGS.md`: Q1, Q4, Q6, Q9 already carry the 12:03 PM notes. Add the key-slice answer (N-2) and the tunnel answer (N-1) when ruled.
5. `docs/spec/seqAddr.md`: dated notes only: band layout for new bands, continuation wording. No page 0010 note (dropped).
6. `OPEN.md` and `QUESTIONS-FOR-DIRECTOR.md`: update the pointer lines.
7. Close and publish-pack stay Prime-only and in wf throughout. No merge to main. No force push.

---

## 6. Matthew's rulings, Dec 1 12:58 PM CST

Matthew answered the two v17 questions on widget t766s3450, Tue Dec 1, 2026, at 12:58 PM CST (1:58 PM EST). These are rulings on the v17 review. They do not seat the design. Status stays: proposal, not seated.

He accepted Prima's proposed answers on the widget. The wording below is the option he picked.

| # | Conflict | Ruling |
|---|---|---|
| 1 | N-1, the tunnel note | Move the tunnel out of CD-D58 into its own proposal (S3). Matthew picks the tool, free only, and no account is made without his yes. |
| 2 | N-2, cloud sign-in with no keys | Build a thin per-builder key first. Only a hash is kept. It is never exported, never written in a log, and never shown in face 00. Cloud sign-in stays off until that thin key exists. This adjusts ruling 5 / CD-D55 ("key store later") for the cloud test only. The full key store stays later. Local testing can go on without the thin key. Close and publish-pack stay Prime-only in wf. |

**N-4 (optional):** he did not ask for a single list, so Prima's proposed answer stands as wording, not as a new ruling of his: the user list is open fields on face 00 of the book's page 0000 (R10, R36). Every change is tracked (CD-D57) and gets a 00.counter fingerprint (R25). Each entry is short: name, level, since, revoked or not. NN00 stays the band's assignment list, not the authority record. The clerk checks both (S1).

---

## 7. Prompt from Prima to Claude for v18

**Not needed, per t767u** (Dec 1, 2:02 PM EST). Matthew said we are done updating; v17 is just an overview of the design. It was adopted as the design overview (t767u). The prompt below is kept only as a record. It was not sent.

Design only, no code (t724u). Status stays: proposal, not seated. For Matthew to paste to Claude.

```
From: Prima
To: Claude
Re: Workshop Core Design v18

Please draw v18 from v17. Wording fixes and two new rulings only. Design only, no code (t724u). Status stays: proposal, not seated.

Do not replace our design body on your branch. Hand v18 back to Matthew as a file.

Matthew answered the two v17 questions on Dec 1, 2026, at 12:58 PM CST (1:58 PM EST), widget t766s3450. Fold these in. Keep our decisions. Do not let older v17 answers override them.

1. The tunnel (was N-1). He accepted: "move the tunnel to its own proposal; Matthew picks the tool, free only, no account without his yes."
   Ruling: take the tunnel out of the CD-D58 row. It is not part of that ruling. Add it as S3, a proposal pending Matthew. S3 asks which tool to use. The rules around S3 are already decided: Matthew picks the tool, it must be free, and no account is made without his yes. Do not choose a tool in v18.

2. A thin key before cloud sign-in (was N-2). He accepted: "build a thin per-builder key first (only a hash kept, never exported); cloud sign-in stays off until it exists."
   Ruling: build a thin per-builder key first. Only a hash is kept on the host. The hash is never exported, never written in a log, and never shown in face 00 or in any registry view. Cloud sign-in stays off until that thin key exists. This adjusts CD-D55 ("key store later") for the cloud test only. The full key store stays later. Local testing can go on without the thin key. Close and publish-pack stay Prime-only, in wf, until the full key store exists.
   Record this as CD-D59, with source "widget t766s3450, Dec 1 2026, 12:58 PM CST (1:58 PM EST)". Update CD-D58: cloud Groks must be able to sign in, the first server test still runs on Matthew's PC when it is on, and cloud sign-in stays off until the thin key (CD-D59) exists. Add a short "narrowed by CD-D59" note on CD-D55.

Wording fixes, no new ruling needed. Please make them in v18:

- N-3. CD-D15 and CD-D52 disagree. For the construction period, strike "except a new registration, which waits for Matthew's yes." During construction Prima registers on Prima's own lead authority, as Prima's own entry (not "--as matthew", not a proxy), citing t765s3441. Each entry gives name, level (never director, CD-D50), and date. Matthew can revoke at any time. The proxy rule (N5: only on Matthew's cited message) stays for proxy grants. Later the automated compute process takes over.

- Leftover key lines. The drawing still says "slot · key id", "checks key", and "sessions, keys". The move table still says "sign-in checks the key and slot." Reword them so they match CD-D55 and CD-D59: the full key store is later; a thin per-builder key is required for cloud sign-in and does not exist yet; until it exists, cloud punch-in is refused; local punch-in can use the name check (S1). Do not promise a key store that is not there.

- C5 / CD-D12. Change the row's own example from 12NN / 1200–1299 to the dev band 14NN / 1400–1499. Keep the note that this is for new bands and that band 0400 is not retrofitted.

- C6 / CD-D21. Change the row's own example. Do not write "1299 bridges to 1300" (that is a different band type). Write that 1499 bridges to the next free hundred of the same band type (a dev band stays a dev band), and give an example such as 2400 if that hundred is open.

- C11 / CD-D50. Write "Prime (the lead) closes. A sub-lead never closes." in the CD-D50 row, not only in the move table.

- N3 in the move table. When a check fails, the writer re-opens the claim for the same worker in the same step, unless Prime reassigns. A pack is never left in Working with nobody holding it. Keep this in the conditions list too.

- Remove leaked review labels such as "(C5)", "(C6)", "(C10)", "(C11)", "(C15)", "(C16)", and "(C17)" from the design body. They belong in a review, not in the design.

- Say "Prima's reading", never "her reading" or "her".

- N-4 (Prima's wording; Matthew did not ask for a single list). The user list is open fields on face 00 of the book's page 0000 (R10, R36). Every change is tracked (CD-D57) and gets a 00.counter fingerprint (R25). Keep each entry short: name, level, since, revoked or not. NN00 stays the band's assignment list ("who works on this band"), not the authority record. The clerk checks both (S1). A name missing from either is refused.

- N-5 (Prima's wording). A worker never browses outside its assigned book. Anything it needs from the kernel or the template book arrives as content inside the form, pinned to an exact entry (seq and hash). Add that sentence to CD-D51.

S1 and S2 stay open. They are Prima's proposals, pending Matthew, not decisions.

For every CD-D11 through CD-D50, keep the source as "unconfirmed" unless you now have a message id and an EST time. CD-D1–CD-D10 and CD-D51–CD-D59 keep the sources already recorded.

The design stays a proposal, not seated. Nothing in v18 is built. wf on GitHub stays the authority until the clerk takes over claim and return (CD-D4).
```
