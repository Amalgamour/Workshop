# Research memo — gate write durability (kill vs power loss)

**Author:** Cursor (Researcher)  
**Date:** 2026-12-24  
**Branch:** `practice/fire-sale-2026-12-24-research`  
**Audience:** Prima, Matthew (roadmap Stage 1 decision)  
**Status:** Research only — **no code or tests changed**; **no durability tests were run for this memo.**

**Proposed repair (roadmap context, not approved):**

- **(a)** On open: recover only when `meta.json` `next_event` is **exactly one less** than a **whole, valid** last line in `events.jsonl`, with an auditable recovery event; all other mismatches still refuse.  
- **(b)** Write `meta.json` only via **temp file + rename** (replace), not in-place `fs::write` on the live path.

**What we already measured (Linux, SIGKILL, throwaway projects):** `jobs/2026-12-23-interrupted-recovery/phase3-kill-window/CURSOR-RUN.md` @ `9d832bf1` on `origin/work/cursor` — meta-lag locks during `returns submit`; **5/250** empty `meta.json`; **0/250** torn last JSONL line in that sweep. **Windows and power loss were not tested.**

**Code under discussion (Workshop `src/gate/store.rs` on this branch):**

- **`append`:** `writeln!` one JSON line to `events.jsonl` → apply event in memory → bump `meta.next_event` → **`write_views()`**. No `sync_all` on the log file (contrast `src/log.rs` `append`, which calls `f.sync_all()` and `sync_dir`).  
- **`write_views`:** `write_json` → `fs::write(path, pretty_json)` for `packs/*`, `workers/*`, `knowledge/*`, `project.json`, **`meta.json`** — no explicit flush/fsync.  
- **Open guard:** `assert_log_complete_vs_meta` refuses when `meta.next_event < log_next` (“meta deflated”) or `meta.next_event > log_next` (truncated log).

**Design anchor (not crash-repair spec):** Workstation v3.2 @ `prima/build` `1c45d00` — **“Log remains truth”**; `events.jsonl` is SoT, views rebuildable (`store.rs` module comment; WS §2d workbook). Layered Intelligence v2.1: L2 Clerk / L4 records — repair is gate engineering, not yet a seated core section.

---

## 1. Durability table (kill vs power loss)

**Legend:** **D** = documented in cited primary source · **I** = inferred from code + OS docs · **U** = unknown / not tested for Workshop gate

**Failure modes:**

- **Kill:** `SIGKILL` or hard process termination while the syscall path is in flight (matches phase3 harness).  
- **Power loss:** host power removed; may lose data in drive/page cache even after `write` returns (stronger than kill unless `fsync` + directory sync).

### Step A — append `events.jsonl` line (`writeln!`, no fsync)

| | Linux kill | Linux power loss | Windows kill | Windows power loss |
|--|------------|------------------|--------------|-------------------|
| **Outcome** | **I:** Line may be **absent**, **whole**, or **partial** at tail; phase3 sweep reported **0/250 torn** under their timing, not a proof of impossibility. | **U** for gate (no fsync): buffered data may never reach media. **D:** `fsync(2)` is the POSIX primitive to push file data to storage (`man7 fsync(2)`); gate does not call it here. | **I:** Same classes as Linux; `WriteFile` may buffer (**D:** `FlushFileBuffers` writes buffered data to device — Microsoft Learn `FlushFileBuffers`). | **U** for gate: without `FlushFileBuffers` / write-through, **I:** higher risk than kill. |
| **Source** | `store.rs` `append` L245–251; `CURSOR-RUN.md`; `fsync(2)` DESCRIPTION | same + `fsync(2)` “system crashes or is rebooted” | `store.rs`; MS `FlushFileBuffers` Remarks | same |

### Step B — in-memory apply + `meta.next_event` bump (no disk yet)

| | Linux kill | Linux power loss | Windows kill | Windows power loss |
|--|------------|------------------|--------------|-------------------|
| **Outcome** | **I:** Lost with process; on disk, previous Step A/C state remains. | **I:** Same as kill unless a previous step reached media. | **I:** Same | **I:** Same |
| **Source** | `store.rs` `append` L252–266 | — | — | — |

### Step C — `write_views` pack/worker/knowledge/project JSON (`fs::write`, no fsync)

| | Linux kill | Linux power loss | Windows kill | Windows power loss |
|--|------------|------------------|--------------|-------------------|
| **Outcome** | **I:** Any view file may be **empty, partial, or stale**; meta may still be old → **skew vs log**. | **U** without fsync per file. | **I:** Same | **U** |

### Step D — `write_views` `meta.json` (`write_json` → `fs::write` in place today)

| | Linux kill | Linux power loss | Windows kill | Windows power loss |
|--|------------|------------------|--------------|-------------------|
| **Outcome** | **I:** Explains **meta deflated** (log advanced in A; meta write incomplete) and **empty meta** (`CURSOR-RUN` 5/250): `fs::write` replaces file content — crash mid-replace → **0 bytes or invalid JSON**. | **U** (untasted on gate). **D:** in-place overwrite is not atomic; rename is the usual fix. | **I:** Same failure classes. **D:** Rust `std::fs::rename` → `MoveFileExW` (with fallback) on Windows (`doc.rust-lang.org/std/fs/fn.rename.html`). | **U** |

---

## 2. Are repairs **(a)** + **(b)** enough? (argue both sides)

### Case 1 — Meta deflated (`meta.next_event` one behind whole last line) — **observed on Linux kill**

| **For (a)+(b)** | **Against / open** |
|-----------------|-------------------|
| **(a)** targets the **exact** failure mode phase3 simulated (whole line `n`, meta still at `n`). | Does not help if the last line is **partial** (different repair / atomic append — see Case 3). |
| **(b)** prevents **empty meta** from in-place truncate on **future** writes if rename is atomic on the volume. | **(b)** alone does not fix **already** empty meta without a separate open rule (refuse + Director repair). |
| Linux **D:** `rename(2)` atomically replaces existing `newpath` (`man7 rename(2)`). Rust exposes same-filesystem rename. | **D:** `rename` on NFS has retransmission caveats (`rename(2) BUGS`). Worldcraft on local disk ≠ NFS, but **U** if gate ever sits on SMB. |
| Windows **D:** `rename` maps to `MoveFileExW` / `SetFileInformationByHandle` per Rust docs; WS03 exercised gate on **windows-latest** CI but **not** this kill matrix. | **Kill tests on Windows:** **U** — roadmap must say so. |

### Case 2 — Empty `meta.json` (0 bytes, EOF parse) — **observed 5/250 Linux kill**

| **For (a)+(b)** | **Against / open** |
|-----------------|-------------------|
| **(b)** write `meta.json.tmp` then `rename` → readers see **old meta or new meta**, not half-written file (**I** + `rename(2)`). | If crash happens **before** first meta exists, still empty — **U** for first-event edge case. |
| Open path can refuse unreadable meta and (separately) offer Director repair — not part of (a) but complementary. | Without **`fsync(tmp)` + `fsync(directory)`** before rename, **power loss** can still yield empty or old meta (**U** on gate; see Case 4). |

### Case 3 — Partial / torn last `events.jsonl` line — **rare in phase3 sweep, not zero in other labs**

| **For (a)+(b)** | **Against / open** |
|-----------------|-------------------|
| **(a)** explicitly requires **whole, valid** last line — refuses otherwise (tamper), does not drop. | **(a)+(b) do not harden the log append**; `REPORT.md` on `work/cursor` separates **p5a** (unacknowledged tear → drop safe) vs **p5c** (post-ack damage → **restore**, never drop). |
| | **I:** Repair **(a)+(b)** is **not** a substitute for **atomic append + fsync** on `events.jsonl` if Matthew wants p5a-class protection. |

### Case 4 — Power loss (all steps) — **untested**

| **For (a)+(b)** | **Against / open** |
|-----------------|-------------------|
| Industry pattern: write temp → **fsync file** → **fsync dir** → **rename** → optional dir fsync gives crash/power semantics close to journaling (**I** + `fsync(2)` directory note). | **U:** Workshop gate **does not** fsync today; **(b)** without fsync is **kill-oriented**, not proven for power. |
| **D:** `fsync(2)` intends survival across crash/reboot for synced file data. | **D:** `fsync` does not guarantee directory entry durability without directory fd sync; drive write cache may lie unless barriers honored — **U** on Matthew’s hardware. |
| | **Contradiction to overclaim:** Marketing “power safe” from rename-only would **contradict** our own evidence scope (Linux SIGKILL only). |

### Case 5 — View JSON files (`packs/*.json`, etc.)

| **For (a)+(b)** | **Against / open** |
|-----------------|-------------------|
| Views are **rebuildable** from log; open/rebuild can refresh after meta repair. | Large `write_views` clears directories first — kill mid-pass could leave **missing packs** until rebuild (**I**). |
| **(a)** fixes meta/log index so `gate rebuild` can run. | **(b)** applies only to `meta.json` in proposal — other views still plain `fs::write` unless scope widens. |

**Summary judgment (research, not ruling):** **(a)+(b)** are **aligned with evidenced Linux kill failures** (meta lag + empty meta) and with **documented** rename semantics, but **not sufficient** to claim **power-loss safety** or **torn-line safety** without further fsync/atomic-log work. Stating otherwise would **contradict** phase3 scope and `REPORT.md` p5a/p5c split.

---

## 3. Disposable test ideas (not run; not approved)

1. **Windows kill sweep** — Port `phase3-kill-window/sweep.py` to `ws.exe` @ WS03 pin on `windows-latest` runner; same buckets (meta-lag, empty meta, torn line). Fills largest roadmap “unknown.”  
2. **Power loss simulation (Linux VM)** — `returns submit` under load; `echo o > /proc/sys/vm/drop_caches` is **not** power loss — use hypervisor **hard power off** during Step D only, Step A only, and Step A→D; inspect disk image offline. **U** today.  
3. **Meta rename + fsync A/B** — Throwaway branch: (b) alone vs (b)+`sync_all(temp)`+`sync_dir(gate)`; measure empty/partial meta rate under SIGKILL (expect power class still **U** without VM test).  
4. **Acknowledged-return truncate (p5c class)** — After successful submit, truncate last line; assert repair **(a)** **refuses** or restore path required — proves we do **not** silently drop (**D-IR-1b** from `REPORT.md`).  
5. **SMB/NFS mount** — Only if Matthew may run gate on network FS; **rename** BUGS note — otherwise skip.

---

## 4. Contradictions and honest limits

| Claim | Plain tension |
|-------|----------------|
| “Phase3 proves lock-up is common in production” | **Contradicts evidence:** rates are **SIGKILL during submit** on **Linux throwaway** books only — **unknown** in real Worldcraft cadence. |
| “(a)+(b) fixes lock-up” | **Partially true** for **meta-lag** and **likely** for **empty meta** on **kill** if rename implemented; **false** as a blanket statement for **power**, **Windows**, **torn lines**, **p5c**. |
| “Page log is durable” | **`log.rs`** fsyncs; **gate `append` does not** — **contradiction if readers assume** one durability story for all `.jsonl` files. |
| “Repair drops damaged line” | **Contradicts** `REPORT.md` / roadmap **1c:** acknowledged return damage must **restore**, not drop. **(a)** only advances meta when the last line is **whole**. |
| “WS03 = Windows safe” | CI proves **functional** gate tests on Windows — **not** kill-window durability (**U**). |

---

## 5. Primary sources (outside repo)

1. **Rust `std::fs::rename`** — https://doc.rust-lang.org/std/fs/fn.rename.html (Unix `rename`; Windows `MoveFileExW` / fallback).  
2. **Linux `rename(2)`** — https://man7.org/linux/man-pages/man2/rename.2.html (atomic replace of `newpath`).  
3. **Linux `fsync(2)`** — https://man7.org/linux/man-pages/man2/fsync.2.html (flush file; directory fsync separate).  
4. **Microsoft `FlushFileBuffers`** — https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers (buffered write behavior).

---

## 6. Repo sources

| Artifact | Location |
|----------|----------|
| Gate `append` / `write_views` / `write_json` | `src/gate/store.rs` |
| Page log fsync + `sync_dir` | `src/log.rs` (approx. L96–145) |
| Phase3 kill record | `origin/work/cursor` — `jobs/2026-12-23-interrupted-recovery/phase3-kill-window/CURSOR-RUN.md` @ `9d832bf1` |
| p5a / p5c / atomic append meaning | `origin/work/cursor` — `jobs/2026-12-23-interrupted-recovery/REPORT.md` |
| Workstation v3.2 / LI v2.1 | `origin/prima/build` @ `1c45d00` — `docs/design/cores/` |

---

*End of memo — no tests executed in preparation of this document.*