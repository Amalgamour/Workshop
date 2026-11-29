# Pin move checklist

From week page section 5 "Pin move".
Cite: `docs/plan/WORK-PAGE-2026-11-26-WEEK.md` lines 96–101.
Matthew said the pin move is "good" (t628u).
Where the live pin is recorded is still open (default: face 08 of door 90.50.10.0400). Mark UNKNOWN until ruled.
Catch 16: the Linux box run decides.

## Today's SHAs

| Name | SHA | Role |
| --- | --- | --- |
| Old pin (live today) | `a823ee284574be3d9f6247925b9088137a27a539` | Builders still pack and run against this |
| Chain start (0423.05.03 return) | `f1e2481a05a95cb506c3f22dec2e35326dbb437a` | N2 default A; accepted helpers; not yet the live pin |
| New pin | UNKNOWN until step 1 | Last accepted commit in the chain after 0408.05.02 closes |

---

## Steps

### 1. Name the pin commit

- Who: Prima.
- Do: Name the pin as the last accepted commit in the chain (0408.05.02's return), after Wave 2 closes.
- Proof: Prima posts the full SHA in the pin record place Matthew rules (or the default face 08 of 90.50.10.0400 if he keeps default A).
- Cite: week page L98; N2 default A (week page L224–228); t628u pin move "good".

### 2. Whole suite at that commit

- Who: Grok-Check on Windows; Prima on Linux on the box.
- Do: Run the whole test suite at the named pin commit. Report only (not a wf check). Use `docs/plan/REPORTS.md`.
- Proof: Both reports list every `test result` line. Windows notes which tests are Windows-only. Linux paste is the deciding paste.
- Cite: week page L99; catch row 16 (Linux decides); Grok-Check job K5 (week page section 6).

### 3. Matthew approves; Prima records

- Who: Matthew approves. Prima records.
- Do: Matthew says the pin is approved. Prima writes the pin SHA where he rules (Q2 / live pin record; default face 08 of door 90.50.10.0400). If that place is still UNKNOWN, stop and ask; do not invent it.
- Proof: A recorded entry (face write or agreed doc) that holds the full SHA and his ref (t-number). N3 default A: after this, Prima packs with the new pin, not a823.
- Cite: week page L100; t628u; week page N3 L230–232; status Q2 default A.

### 4. Rebuild each Grok folder's wf-bin

- Who: Each Grok folder rebuilds. Grok-Check confirms. Prima writes the setup prompts once the pin commit exists.
- Do: Rebuild wf at the new pin in each Grok work folder. Grok-Check confirms each folder's wf version matches the pin.
- Proof: Grok-Check report lists each folder path and `wf` version / commit. No folder still runs a823 after confirm.
- Cite: week page L101; Grok-Check job K6.

---

## Stop if

- 0408.05.02 is not closed.
- Linux and Windows disagree and the failure is not already named as Windows-only.
- The live pin record place is still UNKNOWN and Matthew has not picked one.
