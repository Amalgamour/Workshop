# Prima Review of Worldcraft L014 (Seqaddr)

- **Reviewed repo:** `Amalgamour/Worldcraft`
- **Branch:** `codex/prelat-carve-lab`
- **Exact reviewed commit:** `824c666ed6cf46b32579c17e6683ecf40e82d846` (L014 package added in `edb802b`)
- **Review date:** Dec 18, 2026 (CST)
- **Status:** Research review only. No Workshop code or production files were modified.

## Framing from the Director (Matthew)

Worldcraft (world ledger), Workshop, and Librarian are different projects solving different problems. Differences in their localized Seqaddr grammars are expected and intentional—Seqaddr was never meant to be one rigid, unchanging grammar across every application.

This review documents:
1. Verification of the L014 offline reproduction.
2. Concrete differences between Worldcraft's L014 grammar, Workshop's grammar, and Librarian-mini's brands, and **why** each project made its choices.
3. What carries over across projects vs. what should stay local to each project's policy.
4. Small, read-only next experiments worth running together.

---

## 1. Offline Reproduction Verification

Reproduced in a clean copy of `Amalgamour/Worldcraft` at `824c666ed6cf46b32579c17e6683ecf40e82d846` (`rustc 1.85.1`):

- `cargo run --release --locked --offline --manifest-path handoffs/prima/L014/labs/grammar/Cargo.toml -- --check` → `ACCEPT L014 pass` (exit 0) on 3/3 runs.
- `cargo test --locked --offline -p seqaddr --lib text::` → 6 passed, 0 failed (18 passed across `--lib`).
- Exact count match:
  - 6,194 parity comparisons, 0 failures
  - 3,111 streamed inputs, 31,397 boundary resumes, 0 panics
  - 3,000 fuzz samples
  - Input checksum `27f99041148ac0b3`, output checksum `377a08a3e1b34765`
- Timing on this box: candidate medians ~39.7 ms vs. S104 ~25.8 ms (~1.55x slower), confirming no speed advantage over S104.

---

## 2. Differences Between Projects — and Why

| Dimension | Worldcraft L014 (World Ledger) | Workshop (`seqaddr-core` / Workstation) | Librarian (`librarian-mini`) | Why they differ |
|---|---|---|---|---|
| **4-digit groups** | Rejected (`FourthDigit` fault) | Required for pages (`90.50.10.0423`, `10.11.21.9999`, `1400`) | Not used (`No DD.SS.BB`) | Workshop organizes books into 4-digit pages (`PP00`–`PP99` bands, `9999` book continuation). Worldcraft's world ledger uses 2-digit spatial axes + optional 3-digit subject. |
| **3-digit groups** | Terminal "subject" (`13.25.099`) | Brand suffix, valid only after a card (`...card.007`); `13.25.099` is rejected | Brand suffix after a word (`worldcraft.001`) | Each project assigns 3 digits to its own leaf concept (subject vs. brand). |
| **Word groups** | Rejected (digits and `.` only) | Allowed for titles, tail words, card keys | Required (`worldcraft.001`) | Workshop models work from titles (D40) and card keys; Librarian-mini keys brands by word + 3-digit number; Worldcraft's world ledger parser is pure numeric coordinates. |
| **Leading dot** | Rejected (`EmptyComponent`) | Legal active-page relative path (`.04`) | Not used | Workshop sessions maintain an active page context so users/tools can reference faces relative to the open page. |
| **`00` and `99` sentinels** | Internal `00` stays spatial; guardian syntax not yet defined/tested; 2-entry toy library labels `13.25.99` and `13.72.00` | `00`/`0000` = door (`PP00` band head); `99`/`9999` = pointer (`PP99` band continuation, `9999` book continuation); rule R9 forbids `00`/`99` on counters | Not used | Workshop scopes `00`/`99` meaning by axis (desk, shelf, book, page vs. counters). In Workshop, `13.25.99` and `13.72.00` are 3-group book containers (`pointer`/`door`), not 4-digit page continuations. |
| **Continuation links** | Agreed to be explicit records; toy table stores no link between tuples | Explicit `target:` link (`kind: continuation`) on face `08`, with required back-link (rule A5.3) | `REF` links | Both projects agree destinations must be explicit records rather than computed from digits; Workshop already enforces two-way link integrity (A5.3). |
| **Streaming** | Chunked `push` + explicit `finish()` terminator | Whole-string `Address::parse(&str)` today | Whole-string today | Streaming is valuable for incremental/networked Worldcraft input; Workshop parses complete address strings in hand-ins. |
| **Terminology: "guardian"** | Used in L013/L014 around reserved world `00` and `00`/`99` roles | Checking module inside the Clerk (D1) and Stage 3 guardianship rules | — | Same word, different roles. Keeping a distinct term for `00`/`99` sentinels (e.g. "door/pointer sentinels") avoids confusion across projects. |

---

## 3. What Carries Over vs. What Stays Local

### Good candidates to share
- **A truly domain-neutral base splitter (tokenizer):** split on `.`, reject empty segments (unless a policy explicitly permits a leading-dot relative prefix), and emit each group's kind (`digits` or `word`), width, and byte offset—without hardcoding "3 digits = subject" or forbidding 4 digits or words.
- **Strict malformed-input discipline:** no whitespace skipping, no silent prefix acceptance, explicit end-of-input (`finish()` when streaming).
- **Explicit continuation link records:** never compute nonadjacent destinations from the address; store links explicitly and validate two-way integrity (like Workshop's A5.3).

### What should stay local to each project's policy
- Width meanings (what 2, 3, or 4 digits mean) and whether words or leading dots are legal.
- Axis-scoped sentinel rules (such as Workshop's R9 counter rule).
- Error categories (e.g., clock vs. grouped error precedence).

### What must stay outside addressing in every project
- Authorization, sign-in, and permissions (Clerk/guardian checks, D40).
- Operations (`Put`, `Tail`, `Copy`, `Promote`).
- Existence, lifecycle state (draft, retired, locked face `00`).
- Link graph integrity (back-links, cycles), versioning/numbering profiles, transactions, crash safety, hash-chained logs, rebuildable views, session active-page context, and inheritance lookup order.

---

## 4. Notes on L014 Limitations & Disagreements

1. **Scope of the L014 pass:** L014 proved parity and streaming cleanly for Worldcraft's grammar, not for a shared Worldcraft+Workshop reader (no Workshop addresses were in the corpus).
2. **Toy library cases:** In `cases.json`, the library rows derive `expected` from the toy table itself (`harness.rs:399-407`), and `13.25.99` / `13.72.00` have no stored link connecting them.
3. **Speed:** No speed advantage over S104 (~1.55x slower here, ~2x slower in published runs).

---

## 5. Suggested Next Experiments (Read-Only / Design First)

1. **Neutral base splitter on paper:** Define a minimal dot/kind/width/offset layer and verify by hand that Worldcraft coordinates, Workshop addresses (`90.50.10.0423.05.01`, `.04`, `...card.007`), and Librarian-mini brands (`worldcraft.001`) all pass into their own local policies without loss.
2. **Real Workshop corpus check:** Run real Workshop addresses from `work/cursor` logs/returns against any proposed shared base to make sure real-world forms are covered.
3. **Continuation graph cases (E009):** Compare Worldcraft's proposed nonadjacent `99` ↔ `00` link tests (missing back-link, cycle, retired target) against Workshop's existing A5.3 tests so both projects learn from the same edge cases.
4. **Axis table for `00`/`99`:** Write a single table showing how each project scopes `00`/`99` by axis, and agree on terminology so "guardian" isn't overloaded.
5. **Cross-project API comparison (E010, later):** Trace one lookup and one authorized write in each project to measure what actually simplifies once local policies and permission checks are accounted for.
