# Withdraw whys for the three held packs

Plan only. No wf run from this file.
Date: Sun Nov 29 2026.
After the wf fix (0408.05.02) makes `withdraw` take `--why`.

Form of why: `reason (ref)` with a real ref in brackets.
Ruling chain: t629u (mark closed with why, then next pass) and M2 (hold until the wf fix, then repack).
Cite: `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md` (held packs; M2).
Cite: week page `docs/plan/WORK-PAGE-2026-11-26-WEEK.md` section 5 Wave 3.

Who may withdraw: the page Prime (wf help on `pass/90.50.10.0423.05.03`: `withdraw <page> <NN>` is prime).

---

## 1. Page 90.50.10.0426 (05.01)

Command (exact):

```
wf withdraw 90.50.10.0426 01 --why "stale start, repack after wf fix (t629u)" --as prima
```

Why text: `stale start, repack after wf fix (t629u)`.
Runner: Prima (must be Prime first).
Precondition:
1. Matthew or current Prime runs set-prime 0426 to prima (M1; t-number UNKNOWN in repo). See `DIRECTOR-COMMANDS.md`.
2. The wf fix is live so `--why` is accepted (0408.05.02 closed; catch 19).
3. 05.01 stays packed and unclaimed (packs log ends at pack).

After withdraw: Prima drafts 05.02 from `0426-05.02-DRAFT.txt`. 0424 must close before that pack (DW4).

---

## 2. Page 90.50.10.0424 (05.01)

Command (exact):

```
wf withdraw 90.50.10.0424 01 --why "stale start, repack after wf fix (t629u)" --as prima
```

Why text: `stale start, repack after wf fix (t629u)`.
Runner: Prima (already Prime on 0424 pack).
Precondition:
1. The wf fix is live so `--why` is accepted (0408.05.02 closed; catch 19).
2. 05.01 stays packed and unclaimed (returns log ends at pack).

After withdraw: Prima drafts 05.02. Draft text for 0424.05.02 is owned by another worker (page 0424). Do not invent it here.

---

## 3. Page 90.50.10.0418 (05.01)

Command (exact):

```
wf withdraw 90.50.10.0418 01 --why "stale start, repack after wf fix (t629u)" --as prima
```

Why text: `stale start, repack after wf fix (t629u)`.
Runner: Prima (already Prime on 0418 pack).
Precondition:
1. The wf fix is live so `--why` is accepted (0408.05.02 closed; catch 19).
2. 05.01 stays packed and unclaimed (packs log ends at pack; X6: cannot run as packed).

After withdraw: Prima drafts 05.02 from `0418-05.02-DRAFT.txt`.
Hold before pack claim: R9 exception for board `05.00` must be approved (M5). See that draft's `stop if`.

---

## Order note

Week page Wave 3 puts the pin move before these rebuilds.
Withdraw itself only needs the wf fix (and set-prime for 0426).
Packing and claiming the 05.02 passes also need the pin move and each page's other waits (DW4, M5).
