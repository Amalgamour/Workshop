# Why collector fire-sale: checker review

State: report only. By Cursor (checker), Thu Dec 10 2026.  
Read: `docs/journal/firesale-2026-12-10/why-collector/DESIGN-ALTERNATIVES.md`, `READ-NOTES.md`, and `scratch/why-collector-spike/`.  
Starting ref: `firesale/why-collector-2026-12-10` at `e154d06d43a13cd7a410e0ffbb589777f35c1bbf`.  
No edits to the spike. No language choice seated here.

## Matthew's wishes (2026-11-07, as stated for this review)

The Librarian knowledge base should become a **why collector**: keep underlying **reasons**, not **recipes** that rot; hold them in a **searchable database**; run **background compute** that looks up **important words as he types** and builds a **connect web**; keep **plain readable pages** inspectable; **not Python** for building it; use a **language he can build and modify himself**; **design ideas and modules before building**.

Repo pins for the same shape: `docs/spec/AGENTS.md` (persistent retrievable store of whys, checkable by a person, options recorded) and `READ-NOTES.md` (Rust, Python out, spike not wired into wf).

## Test run (checker)

Command: `cargo test` in `scratch/why-collector-spike/`.

| Suite | Passed | Failed |
|---|---|---|
| Unit (`src/lib.rs`) | 8 | 0 |
| Integration (`tests/collector.rs`) | 18 | 0 |
| **Total** | **26** | **0** |

Matches the counts in `DESIGN-ALTERNATIVES.md`.

## What matches

| Wish | Evidence |
|---|---|
| Reasons, not recipes | Indexes and returns face 04 `why:` lines verbatim; face 02 treated as recipe in notes. Missing why is a hole, not invented. |
| Plain pages stay the source and inspectable | Pages are only input; derived `why-index.txt` is labeled derived and not read back. Spike does not write the book (D85). |
| Searchable store | Inverted index (word → pages); `suggest` and `type` rank by typed words; plain-text index file a person can open (design A). |
| Connect web | `web` and typing view: `written`, `one-way`, `shared-word` (suggestion only, not written to face 08). |
| Important words as he types | `why-collector type` grows suggest + web per important word; filler dropped (R11 reading in `words.rs`). |
| Not Python | Spike is Rust; design explicitly sets aside Python. |
| Language he can read and change | Rust, standard library only, no extra crates; modules map to the seven shared design modules. |
| Ideas and modules before building | `DESIGN-ALTERNATIVES.md` defines seven modules and three stores before the spike; spike implements store A. |
| Design options with reasons | Three stores scored against axioms; Q1–Q7 with suggested defaults, none ruled. |

## What misses or is only partial

| Wish | Gap |
|---|---|
| **Searchable database** | Built store is a **plain derived text file** plus in-memory maps. SQLite (alternative B) is documented but **not built**. If “database” means a query engine or SQL file, that choice is still open (Q1). |
| **Background compute** | No long-running process, no folder watcher, no hook into `WordBox` / the Next.js word screen. Each CLI command **rereads the folder**. Typing behavior is demonstrated by `type`, not by live background service (Q6). |
| **Integrated Librarian / Workshop** | Spike lives under `scratch/`, not in the workspace, **not wired to compute or the app**. |
| **Hot lookup between keystrokes** | `type` rebuilds index once per run then ranks from memory; design notes D136 hot-path and “map kept hot between keystrokes” were **not measured** in the spike. |
| **Single word list (axiom 2)** | `words.rs` copies `crates/ask` provisionally; two lists can drift until Q5 is closed. |

## Is the spike **language** decided?

**No**, not by a **Director ruling** on this job.

- `DESIGN-ALTERNATIVES.md` and `READ-NOTES.md` both say **design / notes, not a ruling**.
- The spike is **Rust** (stdlib only). That follows **decision D90** (core and compute in Rust) and the fire-sale worker’s reading of Matthew’s ask in `READ-NOTES.md`. D90 is a **spec index row**, not an entry in `docs/spec/DIRECTOR-RULINGS.md` seating this spike.
- **Store** choice (plain file vs SQLite vs memory-only) is explicitly **not decided** (Q1). That is separate from language, but the spike **implements** alternative A in Rust without a ruling that A is the product store either.

**Checker conclusion:** Implementation language for the scratch spike is **Rust as built**. A **recorded Director ruling** does not close “why collector build language” for a seated product. D90 aligns Workshop compute with Rust; it does not replace a ruling on this fire-sale deliverable. Do **not** treat Python as the build language (Matthew ruled that out; spike complies).

## Spike vs design note

The spike matches **alternative A** (plain-file index) with **C’s typing shape** (suggest on memory before/while writing plain output). Module layout in `src/lib.rs`: `page`, `words`, `index`, `plain`, `suggest`, `web`, `typing` — consistent with Read/Parse/Words/Index/Plain/Suggest/Web/Rebuild described in the design doc. README behavior matches documented tests (sample `what is my name`, holes for brand without 04, stable render, non-ASCII skip).

## Questions for Matthew

Questions **Q1–Q7** are already written in four parts in `DESIGN-ALTERNATIVES.md`. This checker does not re-seat them; they remain open.

**New (checker):**

### Q8. Must lookup stay hot in a background process?

**Question:** For “background compute as I type,” is a **long-running** reader required (index built once, then suggest on each pause), or is **rebuild-on-open / per CLI session** enough until the app calls a compute route?

**Why it matters:** The spike proves ranking and web growth but **does not** run in the background or watch the folder. Wrong default either over-builds (daemon, stale index) or under-delivers (full reread every session feels unlike “as I type” in the UI).

**Options:**

- A. Long-running compute process: build index at start (or on watch), keep maps hot, expose read-only suggest/web over HTTP or IPC.
- B. Session CLI / command per search: full reread acceptable at personal-library size (spike timings); app calls compute when the word screen opens.
- C. Rebuild inside the Next.js app by reading pages (splits word rules; design discourages).

**Suggested default:** A for the word screen experience Matthew described; B as the spike’s honest current scope until Q6 picks a route.

---

*Checker did not edit `scratch/why-collector-spike/`, seat a page, or merge branches.*