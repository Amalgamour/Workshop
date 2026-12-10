# Review: "Sequence Addressing" (Fisher, Sept 2026)

**Audience note:** This document is written for an AI system assisting with revision, not for human presentation. Items are atomic, tagged by severity, and phrased as actions where possible. Treat each item as an independent ticket; do not assume ordering unless stated.

**Source doc:** Fisher-Sequence-Addressing-2026.docx
**Context:** This paper formalizes the addressing scheme underlying the "Librarian" (Lib) project — the desk/shelf/book/class/page schema is Librarian's coordinate system. Fixes here should stay consistent with Librarian's clerk/gateway architecture.

---

## 1. Severity legend

- `BLOCKING` — undermines a core claim of the paper; fix before further circulation
- `MAJOR` — a competent reviewer will flag this; fixable without changing the model
- `MINOR` — precision/credibility issue; low effort, worth doing
- `SCOPE` — not a defect, but a decision the author needs to make explicitly

---

## 2. Prior art / Related Work gaps — `MAJOR`

Section 2 positions DNS labels and OIDs as the "closest industrial cousins." This is incomplete and will read as if the author doesn't know the neighboring literature. Three specific omissions:

1. **CIDR / IP addressing.** All-zero host bits = network address (control-plane entry); all-one host bits = broadcast (reserved, non-member). This is the START/END sentinel convention already in production since the 1990s, per-axis analog included (subnet masking = axis-width scoping). Closer cousin than DNS or OID.
   - *Patch:* Add §2.x "Network prefixes." State the parallel, then state the actual delta: sequence addressing generalizes this to N schema-declared axes instead of one fixed 32/128-bit field, and adds per-axis reserved domains (DNS/CIDR have no equivalent of the "10–98 reserved" middle band).
2. **FAT filesystem cluster-chain markers.** Reserved low values = free/unallocated; reserved high values = end-of-chain, do-not-follow. This is Section 4's "canonical END, do not follow for direct lookup" almost verbatim, at the allocation-table level instead of the corpus level.
   - *Patch:* Add to §2.2 alongside inodes. Sharpens the claim in §4 by showing the "don't invent a hop" rule already has a filesystem precedent — strengthens rather than weakens the paper.
3. **Library classification (LCC, Dewey Decimal).** The paper's own metaphor (desk/shelf/book/class/page) is literally library science vocabulary. Not citing hierarchical library notation, given the paper is adjacent to a project called "Librarian," will be the first thing a careful reader notices.
   - *Patch:* Add §2.x. State the difference explicitly: DDC/LCC classify *content* (what a book is about); sequence addressing classifies *location and role* (where a record sits and whether it's control or payload). This distinction is worth stating in the paper's own words — it's a real difference, not just an oversight cover.

**Net effect of this section if unaddressed:** the paper's central claim ("this is the missing primitive," §2.5) reads as unaware of its closest relatives rather than as a deliberate synthesis of them. Fixing §2 makes the synthesis claim *stronger*, not weaker — each addition above gives sequence addressing a real point of differentiation to state.

---

## 3. Formalization gaps — `BLOCKING` for standards-track credibility, `MAJOR` otherwise

The paper claims (§5, §6) that independent implementations can reproduce identical behavior from published test vectors. Two prerequisites for that claim are missing:

1. **No formal grammar for the address string.** Prose + one figure (Fig. 1) is not sufficient for two implementers to agree on parsing edge cases (leading zeros, separator handling, whitespace, malformed axis width).
   - *Patch:* Write the grammar in ABNF (RFC 5234 style) before anything else in this list. This is the single highest-leverage fix — most other formalization gaps become sub-cases of the grammar doc.
2. **No allocation algorithm.** §3.4 and §6 state that a "class registry and page allocator" assign the first payload address, and that "class overflow opens a new book," but the actual procedure is undefined: who assigns the next book number, what happens under concurrent writers, whether allocation is monotonic or can reuse freed slots.
   - *Patch:* This is where two conformant implementations will diverge first. Needs either (a) a reference allocation algorithm in the paper, or (b) an explicit statement that allocation policy is out-of-scope and implementation-defined — but if (b), §6's "independent implementation" claim needs to be narrowed to "address classification and Path A envelopes," not the whole system.

**Decision needed from author (`SCOPE`):** is this paper specifying the *address format* only, or the *address format + allocation system*? Right now it reads as attempting both but only formalizing the former. Recommend narrowing the paper's claims to match what's actually specified, and moving allocation to a companion doc (this maps naturally onto Librarian's own clerk/allocator split).

---

## 4. Path A (integrity envelope) gaps — `MAJOR`

Section 5 is the most standards-adjacent part of the paper (JCS, HMAC, Kerckhoffs) but is under-specified relative to its own ambitions:

- No named hash algorithm for "content hash of the body" — pick one, state it, don't leave it implicit.
- No key-rotation or revocation mechanism beyond "products will add an online ledger" — explicitly deferred, but the paper lists a `revision` field without describing what enforces revision monotonicity or how an old signed envelope is treated on replay.
- No anti-replay treatment. If `revision` exists as a field, something must define what a verifier does when it sees a lower revision with a valid signature.

*Patch:* Either (a) specify hash algorithm + revision-monotonicity check + replay handling now, or (b) explicitly scope Path A as "authentication of a single canonical snapshot," and state that revision ordering, revocation, and replay defense are a separate, unspecified layer. Option (b) is consistent with the paper's own "that is a product property, not a property of the address" move used elsewhere in §5 — reuse that same disclaiming pattern here for consistency.

---

## 5. Deferred problems that are load-bearing — `SCOPE`

Section 7 defers dense allocation, migration, and repair as "neighboring problems." This is a reasonable scoping choice for an essay, but these determine whether the scheme is usable at real corpus scale, so the deferral should be explicit and bounded rather than implied.

*Patch:* Add one sentence per deferred item stating (a) why it's out of scope for this paper specifically, and (b) what paper/spec is expected to cover it. Right now the reader can't tell if these are "future work" or "solved elsewhere and just not cited."

---

## 6. Evidentiary gap — `MAJOR`

The paper claims publishable test vectors (§6) and reproducibility (§5) as differentiators but ships neither an implementation nor actual test vectors. This is the single biggest credibility gap relative to the paper's own stated standard ("that is the difference between a motto and a coordinate," §6).

*Patch, in priority order:*
1. A minimal reference implementation of: axis classification, ancestor-suffix climb, canonical END validation.
2. 5–10 published test vectors covering: valid member address, START at multiple axes, canonical END, invalid double-END, reserved-domain value, mixed-zero (fractal local override) case.
3. A JCS-canonicalized Path A envelope example with computed HMAC, so an implementer can verify their own JCS step independently of the addressing logic.

---

## 7. What NOT to change

For calibration — these are load-bearing and correctly scoped as-is, do not "fix" them:

- §3.5 (location ≠ identity ≠ role ≠ integrity ≠ permission). This is the paper's strongest claim. Keep as-is; if anything, cite it earlier (currently buried at §3.5, could be foreshadowed in the abstract more forcefully).
- The "refuse invention" framing (§6) — the design is explicitly built against LLM-agent hallucination failure modes, which is the actual novel angle relative to classical addressing literature (CIDR/FAT/DNS never had to defend against a reader that guesses). This should be stated as the paper's primary contribution, not one bullet among six in §6.
- The prefix-vs-object distinction (§3.4). Correct and necessary; no changes needed.

---

## 8. Suggested revision order

1. Grammar (§3, ABNF) — unblocks everything downstream.
2. Related Work additions (§2) — cheap, high credibility return.
3. Scope decision on allocation (§3.4/§6) — determines how much of §3.3 must change.
4. Path A specifics (§5) — hash algo, revision handling.
5. Reference implementation + test vectors — do this last; it will surface grammar/algorithm bugs from steps 1–3 for free.

---

## 9. One-line summary for a patching pass

The paper's core design principle (§3.5) and its novel angle (anti-hallucination address semantics, §6) are sound and should not be touched. The gaps are entirely in formalization and evidence, not in the underlying model: missing grammar, missing allocation algorithm, missing citations to CIDR/FAT/DDC, missing test vectors. Patch in the order listed in §8.
