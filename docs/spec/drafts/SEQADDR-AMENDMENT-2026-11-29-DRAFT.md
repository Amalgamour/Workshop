# DRAFT — SeqAddr amendment (2026-11-29)

**DRAFT.** Not seated. Not law.
Do not edit `docs/spec/seqAddr.md` in this pack.
Prima seats changes after Matthew's OK.

Pack P4. Branch `cloud/stage2-spec-kit-2026-11-29`.
Base file: `docs/spec/seqAddr.md` on `origin/prima/build` at `24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`.
Line numbers re-checked against that file on 2026-11-29.

Source of needed changes:
`docs/spec/STAGE-PAGE-SPACES-NOTES.md` Follow-up C (lines 147-181).

Naming note (Note 6, NOTES lines 121):
In Matthew's answers, "N0", "N4", "N7" mean the hundreds roles.
In `seqAddr.md` §6.1, the second digit is called `D`, and the first digit (thousands) is called `N`.
The amendment must keep those two uses of "N" clear.

Job range:
Proposed default for new templated bands: jobs on `NN02-NN98`.
**For Matthew.** Not seated.
Cite: pack Context; NOTES Prima note 1 (line 127).

---

## How to read each block

For every Follow-up C line:

1. Current text (quoted from `seqAddr.md`).
2. Proposed new text.
3. Note it rests on.

---

## A. §6.1 Bands — lines 238-247

### Line 238

**Current text:**

> A page number reads as `NDNN`. `D`, the second digit, is the band.

**New text:**

> A page number reads as `TDHH`. `T` is the thousands digit. `D` is the hundreds digit (the band). `HH` is the item in the band.
> Inside a stage thousand, the hundreds roles are: `D=0` (N0) = plan, MVP, specs, design, docs; `D=4` (N4) = the dev or workflow space we start with; `D=7` (N7) = labs; every other `D` = TBD until work is named.
> Speech "N0 / N4 / N7" means these hundreds roles. It is not the thousands digit `T` in this formula.

**Rests on:** Note 6 (`STAGE-PAGE-SPACES-NOTES.md` lines 98-121); Follow-up C lines 153-154.

---

### Lines 240-243 (worked example)

**Current text:**

```
0 4 23
N D NN     D = 4 = dev band, NN = 23 = item in the band
```

**New text:**

```
1 4 23
T D HH     T = 1 = Stage 2's thousand; D = 4 = N4 dev band we start with; HH = 23 = item in the band
```

> Read `D=4` inside a stage thousand that also has N0 (`T000-T099`) and N7 (`T700-T799`), not as the only stage band in that thousand.

**Rests on:** Note 6; Follow-up C lines 154-155; `STAGE-PAGE-SPACES.md` §2.

---

### Line 245

**Current text:**

> - Every band is exactly 100 pages, `PP00-PP99`.

**New text:**

> - Every band is exactly 100 pages, `PP00-PP99`. (Unchanged.)

**Rests on:** Follow-up C does not ask to change this line. Kept for the 238-247 block.

---

### Line 246

**Current text:**

> - Every page at or above `0100` ending in `00` is a band head, holding the band's definition and contents.

**New text:**

> - Every page at or above `0100` ending in `00` is a band head (grammar name). It is also the band's **register** and the **entry sentinel** (NN00): the door into the location. The register is controlled by the compute. A Prime can create a band for work. Every band of this kind is created from templates. It holds the band's definition and contents.

**Rests on:** Notes 1 and 2; Follow-up C line 155-156.

---

### Line 247

**Current text:**

> - `PP99` is the band's continuation.

**New text:**

> - `PP99` (NN99) is the band's continuation sentinel. "Door" names the sentinel pair NN00 and NN99. NN00 is the way in. NN99 points to the continuation. The chain runs NN00, then NN99, then the next NN00, and so on.

**Rests on:** Note 2 (`STAGE-PAGE-SPACES-NOTES.md` lines 33-40); Follow-up C line 156-157.

---

## B. §10.1 rule 4 — line 328

**Current text:**

> 4. **For now, work starts in band 0400. The band head, the page ending in 00, is the band's door.** "start your work in 0400 for pages for this." and "with 0400 being the door as it ends in 00." [t413u.md:9]; "Yes, the band head is the band's door" [t420.md:4]. Job pages sit on `NN01-NN98` (the head is the door, and `PP99` is the continuation).

**New text:**

> 4. **Stage 1 work stays in band 0400 for now.** The band head ending in 00 is the register (NN00) and the entry half of the door. "Door" means the sentinel pair NN00 and NN99: NN00 is the door into the location; NN99 points to the continuation. [t413u.md:9; t420.md:4; Note 2].
> When a new workflow band is set up under the Q2 template, NN00 is the register, NN01 is the master authority, lead and frame, and NN99 is continuation. **Proposed default for Matthew (not seated): job pages sit on `NN02-NN98`.** Until Matthew seats that default, Stage 1's older job range `NN01-NN98` stays as written for band 0400 only.

**Rests on:** Note 2; Q2 (`STAGE-PAGE-SPACES.md` lines 15-16); Follow-up C lines 158-162; Prima note 1 (jobs on NN02-NN98 dropped as a seated call; remains a proposal for the amendment).

---

## C. §10.2 — line 338

**Current text:**

> - Line 241 ("a band head"): rule 4 adds that the band head is also the band's door. This updates the reading at `DIRECTOR-RULINGS.md:57` ("Door" only for the all-zero sentinel), which stays as written.

**New text:**

> - Line 246 ("a band head"): rule 4 adds that the band head (NN00) is the register and the entry sentinel. "Door" names the pair NN00 and NN99 (Note 2). This updates the reading at `DIRECTOR-RULINGS.md:57` ("Door" only for the all-zero sentinel), which stays as written until a later ruling file records the Stage 2+ sense of "door".

**Rests on:** Note 2; Follow-up C line 166-167.

---

## D. §10.2 — line 339

**Current text:**

> - Line 242 (`PP99` continuation) and lines 257-258 (overflow): rule 4's job range `NN01-NN98` follows from them.

**New text:**

> - Line 247 (`PP99` continuation) and lines 257-258 (overflow): Stage 1 band 0400 still reads job pages on `NN01-NN98`. For new Q2-templated bands, the **proposed default for Matthew** is jobs on `NN02-NN98` (NN00 register, NN01 master, NN99 continuation). Not seated until he answers.

**Rests on:** Follow-up C line 167-168; Prima note 1; pack Context.

---

## E. §11.1 rule 1 — line 356

**Current text:**

> 1. **Labs have their own band, `DD.SS.BB.0700-0799`.** The second digit 7 is the band (line 233). Its band head `0700` is its door (section 10, rule 4). Labs sit on `0701-0798`. `0799` is the band's continuation (line 242), not a lab. [t434.md:24, t432u]

**New text:**

> 1. **Stage 1 labs stay in band `DD.SS.BB.0700-0799`.** The hundreds digit 7 is N7. Its band head `0700` is its register / entry sentinel. Labs sit on `0701-0798`. `0799` is the band's continuation, not a lab. [t434.md:24, t432u]
> **For Stage 2 and later, labs go in that stage's N7 hundred** (Stage 2: `1700-1799`; Stage 3: `2700-2799`; and so on). The shared 0700 default is dropped for Stage 2+. [Notes 5 and 6]

**Rests on:** Notes 5 and 6; Follow-up C lines 176-177; Prima note 2.

---

## F. §11.1 rule 2 — line 357

**Current text:**

> 2. **A lab is reusable.** One lab serves many work pages, across stage bands. Lab code is not copied into each page. [t432u; t425u.md:3]

**New text:**

> 2. **A lab is reusable.** One lab may serve many work pages by written links. Lab code is not copied into each page. [t432u; t425u.md:3]
> Reuse by links still holds for Stage 2+. The older reading "one shared lab band for every stage" does not hold for Stage 2+ (each stage has its own N7). [Note 5; Prima note 2]

**Rests on:** Note 5; Follow-up C lines 178-179.

---

## G. §11.1 rule 4 — line 359

**Current text:**

> 4. **Stage bands are one per thousand, second digit 4: `0400, 1400, 2400 ... 9400`.** Each is a dev band (line 237). With ten stage bands none of them lands on the lab band. Matthew said "and so on" (t434.md:26); `9400` as the last is the reading of that, since `10400` is not a page number. [t434.md:26]

**New text:**

> 4. **Stage 2 and later use a full thousand each.** Stage 2 starts at 1000; Stage 3 at 2000; and so on. [frame Nov 28 words; Note 3; Note 6]
> Inside each stage thousand, the hundreds roles are: N0 (e.g. 1000) = MVP, specs, design, docs; N4 (e.g. 1400) = the dev or workflow space we start with; N7 (e.g. 1700) = labs; every other hundred = TBD. [Note 6]
> Stage 1 stays at `0400-0499`, with labs at `0700-0799`. [Note 5; `STAGE-PAGE-SPACES.md` §6]
> The old reading "one D=4 band per thousand is the whole stage" (`0400, 1400, 2400 … 9400`) does not match these answers for Stage 2+. [Follow-up C; Note 6]
> End of the book: if we reach 9998, **9999 points to the next book**, which starts work at **0100** and goes in 1000-page stage spaces. The thousands digit carries no meaning of its own; meaning lives at the hundreds behind each NN00. [Note 4]

**Rests on:** Notes 3, 4, 5, 6; Follow-up C lines 169-173; frame Nov 28 stage-start words.

---

## H. §11.2 — line 363

**Current text:**

> - Lines 224-225: `0700` sits in the kernel-modelled range. `1400-9400` sit in `1000-9998`, "user space; users design their own bands". Stage bands there are placed by t434 for this build; this note does not close user space to users.

**New text:**

> - Lines 224-225: Stage 1 labs at `0700` sit in the kernel-modelled range. Stage 2+ stage thousands sit in `1000-9998` user space, starting at 1000, 2000, and so on, with N0 / N4 / N7 inside each thousand (Note 6). This does not close user space to users. The older "only `1400-9400` are the later stage bands" reading is superseded for Stage 2+.

**Rests on:** Note 6; Follow-up C lines 179-180.

---

## I. What this draft does not change

- It does not edit `docs/spec/seqAddr.md`.
- It does not seat the job range.
- It does not resolve M5 / R9 (`05.00`). That is a separate draft: `docs/spec/drafts/R9-EXCEPTION-05-00-DRAFT.md`.
- It does not retrofit Stage 1 addresses `0401` or `0402`.

End of draft.
