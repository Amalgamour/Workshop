# DRAFT — Core sign-in: research (rev 2)

**DRAFT. Not seated.** Phase 1 of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (cited below as WO).
Builder: Claude. Base: `prima/build` at `35cc5d31ac8a0464537602e3b2e38f98a4447e02`.
Nothing here was signed up for, stood up or paid for (WO §4).
Every price is an **ESTIMATE** from public pages read on 2026-11-30. Prices move, so Matthew should check the vendor's own page before picking.
A guess is marked **UNKNOWN**.

**Rev 2 (2026-12-01)** follows Matthew's rulings D1–D50 in the Workshop Core Design, v15 (cited as CD Dn). §1 and §2 are unchanged. §3 to §7 are rewritten:
- The clerk runs on Matthew's PC first (CD D11, D16).
- Sign-in is an honor system for now (CD D44).
- There is no GitHub mirror (CD D47).

Companion files: `DESIGN.md`, `TEST-PLAN.md`, `QUESTIONS.md`, `RETURN.md` in this folder.

---

## 0. Why this file exists

- **Axiom 9 (trial).** Before we build a new thing, open what already does this job, in wf and outside it. New is not proof.
- **Axiom 2 (fractal).** Take what is agreed elsewhere. Do not reinvent a lease or a registry.
- **Axiom 4 (why).** Each "take" and "leave" below carries its reason.
- **WO §3** asks for prior art, hosting with cost, reach, auth, revocation, durability, and the link to wf and SeqAddr.

---

## 1. What we already have (the predecessor, read first)

Axiom 9 says to open the predecessor first. Here, wf and the compute crate already do parts of this job.

| Piece | What it does today | Cite | What it means for sign-in |
|---|---|---|---|
| Typed actor | `who` is `--as` or `WF_AS`. Any name is accepted. | `src/lib.rs:132` on `returns` `a7f2175b`; `:134` at pin `3a88c649` | Identity is a claim, not a proof. This is the gap (WO §1). |
| Log time | Time comes from the caller's own clock. `WF_NOW` overrides it. | `src/log.rs:32-43` (pin and `returns`) | A wf time is **client-reported**. The service must use its own clock. |
| Durable append | Each entry is written and `sync_all`ed before wf answers. | `src/log.rs:96-103` on `returns` | Same rule for the service: fsync before reply. |
| Hash chain | Each line holds `prev`, the sha256 of the line before. | `src/log.rs:1-3` | The service log uses the same chain, so one lineage reads the same way (axiom 6). |
| Page lock | `.wf-lock` file, created with `create_new`, 5 s retry. | `src/lib.rs:85-114` on `returns` | Works on one disk only. Two machines are not covered. |
| First claim wins | Claim is first-wins on one log. | `src/lib.rs:29` help; `tests/wf.rs:154`, `:466` (eight claim runs leave one claim) | Proven on one folder. Across clones, the race lands at git push and intake (catch 1). |
| Lockout | One worker holds face 01, 04 or 05. First lockout wins. Holder releases, or Prime/person overrides. | `src/lib.rs:39-41`; `src/page.rs` `Hold` | wf already has a **lease without a timer**. The punch clock should not replace it. |
| Board | `wf board` columns: Draft, Ready, Working, Waiting check, Checked, Closed. STALE after 24 h. Read only. | `README.md:85-93` on `returns` | The work card should map to these columns, not invent new ones where they exist (axiom 2). |
| Entry kinds | 20 kinds. No session, punch or assign kind. | `src/page.rs:199-200` on `returns` | A wf "assign" does not exist. Assignment is new. |
| Compute tokens | `books/.identities` maps secret tokens to names. The compute sets `by` from the token and ignores the body's `by`. | `crates/compute/src/identity.rs:1-9`, `:73-79` | Good shape: the server decides who you are. Weak spots: plain tokens on disk, no key id, no revoke record, no expiry. |
| Reader sign-in | Paste a token; the app checks it. | `app/components/WhoAmI.tsx:11-35` | A person-facing sign-in. Not for a model in a shell. |
| Compute model | One compute owns the books. Writes are proposals. Only the compute writes. | `docs/spec/format.md` §1.2, §3.1, §4.1 | Sign-in is part of the compute clerk, the one writer (CD D1). Rev 1's two-writer conflict is gone. |

---

## 2. Prior art: punch clocks, leases, registries

Each row: what it is, what we take, what we leave, and why.

### 2.1 Punch clocks (time and attendance)

- **What it is.** A worker punches in and out. The clock, not the worker, writes the time. An open punch with no close is shown as an exception for a supervisor to fix. It is never closed by guessing.
- **Take.**
  - Server time only. A typed time is a report, not a punch (KINDS.md §3: `timestamp` is compute-filled; nobody types it).
  - A missing punch-out is an **exception shown to a person**, not an automatic close.
  - A correction is a new entry that points at the old one (axiom 6).
- **Leave.**
  - Pay rules, rounding, break rules. Not our problem.
  - Badge hardware. Our "badge" is a key (§5).
- **Cite.** US DOL, recordkeeping for hours worked: https://www.dol.gov/agencies/whd/fact-sheets/21-flsa-recordkeeping (the record shows when work starts and stops; corrections are records too).

### 2.2 Leases and locks

- **What it is.** A holder gets a time-limited right. It must renew. If it stops renewing, the lease expires and someone else may take it.
  - Chubby: https://research.google/pubs/the-chubby-lock-service-for-loosely-coupled-distributed-systems/
  - etcd leases: https://etcd.io/docs/v3.5/learning/api/#lease-api
  - Kubernetes `Lease` objects for heartbeats and leader election: https://kubernetes.io/docs/concepts/architecture/leases/
- **Take.**
  - **Heartbeat** from a working client, so the board can say "silent since T".
  - **Fencing number** (Kleppmann, https://martin.kleppmann.com/2016/02/08/how-to-do-distributed-locking.html): each assignment gets a rising number. A late write from an old holder carries an old number and is refused.
  - **Compare-and-set** for the assigner (etcd `Txn`: https://etcd.io/docs/v3.5/learning/api/#transaction). The assigner says "I read the clock at seq N". If the clock moved, the assign is refused and the assigner must read again.
- **Leave.**
  - **Expiry that releases the hold.** In a lease system, a missed renewal frees the lock. WO §2.3 and t709u forbid that: a stale clock record must never release a wf claim by itself. So our heartbeats only **mark** staleness. Only wf (`withdraw`, `release --override`, a person) releases.
  - Consensus clusters (Raft, Paxos). One small node is enough for a handful of builders. Cost and complexity are not earned yet (TEAM-ROLES-PROPOSAL.md rule 6: nothing runs unless it earns its cost).

### 2.3 Job queues

- **What it is.** A worker takes a job. The job is hidden from others for a time. If not finished, it comes back.
  - Amazon SQS visibility timeout: https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-visibility-timeout.html
  - Postgres `SELECT ... FOR UPDATE SKIP LOCKED` queues: https://www.postgresql.org/docs/current/sql-select.html#SQL-FOR-UPDATE-SHARE
- **Take.**
  - **Check and reserve in one transaction.** This is what WO §3 asks for refusal mode.
  - **Idempotency keys** for retries: https://docs.stripe.com/api/idempotent_requests . A retry with the same request id returns the first answer and writes nothing new. This is how a retry avoids a second work interval (WO §6 test 6).
- **Leave.**
  - **Auto return to the queue.** Same reason as leases: the clock does not release a wf claim.
  - At-least-once delivery that runs a job twice. Our "job" is a person-granted pass; a double start is a conflict to show, not a feature.

### 2.4 Agent and service registries

- **What it is.** A service registers its name and address. A health check marks it passing or critical.
  - Consul service registry and TTL checks: https://developer.hashicorp.com/consul/docs/services/usage/checks#ttl-checks
  - Agent cards in the A2A protocol (a published card that says what an agent is and can do): https://a2a-protocol.org/latest/specification/
- **Take.**
  - A **registry entry per builder slot**: name, lead, who registered it, which key ids are live.
  - A **card** that others read before handing work. Ours is the work card.
  - **Health as a mark, not a decision.** Consul shows "critical"; it does not delete the service.
- **Leave.**
  - Self-registration. In Consul a service registers itself. Here **a person registers a slot** (axiom 1: authority is granted, never claimed).
  - Capability claims as truth. An A2A card's "skills" are self-described. We mark self-description as **reported** (DESIGN.md §3).

### 2.5 Device sign-in and API keys

- **What it is.**
  - OAuth device flow (RFC 8628): a client with no browser shows a code; a person approves it elsewhere. https://www.rfc-editor.org/rfc/rfc8628
  - Scoped API keys with a visible key id and a secret shown once (GitHub fine-grained tokens: https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens ).
  - Short-lived tokens traded from a long-lived one (OAuth 2.0 token exchange, RFC 8693): https://www.rfc-editor.org/rfc/rfc8693
- **Take.**
  - **Key id plus secret.** The id is public and goes in records. The secret never does.
  - **Store only a hash** of the secret on the server (same idea as password storage: https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html ; for long random keys a plain SHA-256 is enough, UNKNOWN whether Matthew wants a slow hash anyway).
  - **Shown once** at issue. Lost means revoke and reissue, never "show it again".
  - **Device flow later**, so a person approves each new machine. Not first build: it needs a person present at every sign-in.
- **Leave.**
  - The `books/.identities` habit of a plain token file inside the repo tree (`identity.rs:3-4`). It is gitignored, but one wrong `git add` leaks it. The service keeps hashes only.

### 2.6 Summary of take and leave

| Take | Leave |
|---|---|
| Server time; exception on a missing punch-out | Auto-close of an open punch |
| Heartbeat marks "silent since" | Expiry that frees a hold or a wf claim |
| Fencing number on each assignment | Consensus cluster |
| Compare-and-set, check plus reserve in one step | Auto re-queue |
| Idempotency key on every write | At-least-once double start |
| Registry entry per slot, made by a person | Self-registration |
| Key id in records, secret only hashed on server | Plain tokens on disk; tokens in prompts |

---

## 3. Where it runs

### 3.1 Now: Matthew's PC (CD D11, D16)

- **The ruling:** test locally on Matthew's PC (WHITE01) first. A VPS comes later, once the clerk is proven. The budget is tight, so nothing is paid for until then.
- **What runs:** one Rust binary with SQLite in WAL mode (`format.md` §5: "Compute: Rust"). No TLS proxy, domain or account is needed.
- **Who can reach it:** only builders working on that PC (CD D16). The clerk listens on `127.0.0.1` only, so nothing is opened to the internet. Cloud builders keep using wf on GitHub until the VPS exists.
- **Cost:** $0.
- **Check and reserve in one step:** yes. SQLite `BEGIN IMMEDIATE` allows one writer at a time.
- **Limits, and what the record does about them:**
  - The clerk is down whenever the PC sleeps or reboots. The clerk writes a `host-start` entry naming the gap (§6). This is acceptable for a test, and it's why the VPS comes later.
  - One disk. The backup copy needs a second place (§6; QUESTIONS.md S2).

### 3.2 Later: a VPS, once it's proven

Kept from rev 1 for when the clerk moves (CD D11). Nothing is picked or signed up for now.

| | Option | Rough monthly cost (ESTIMATE, USD) | Notes |
|---|---|---|---|
| A | Small Linux VPS (DigitalOcean Basic, Toronto; or Hetzner CX23) | ~$7 | the same binary unchanged. Someone patches the OS (UNKNOWN who) |
| B | Fly.io, one machine plus a volume | ~$3-4 | the same binary. One host per volume. Prices changed in 2026 |
| C | Cloudflare Workers plus one Durable Object | $5 minimum | least work to run, but tied to Cloudflare's runtime, and Rust only through Wasm |

Sources (read 2026-11-30, via search snippets; confirm on the vendor pages):
- DigitalOcean: https://www.digitalocean.com/pricing/droplets
- Hetzner: https://www.hetzner.com/cloud/cost-optimized
- Fly.io: https://fly.io/docs/about/pricing/
- Cloudflare: https://developers.cloudflare.com/durable-objects/platform/pricing/

Moving later is a copy of one binary and one database file, because every option runs the same program.

---

## 4. How a builder reaches it

- **HTTP and JSON on `127.0.0.1`**, from a shell on WHITE01. Every builder already has `curl` (Windows 10 ships `curl.exe`). A thin client command can come later.
- Models get **content only**. Addresses are never in what the clerk sends a model. Models work from page number and title (CD D40, D42).
- Cloud builders and the Linux box don't connect until the VPS (CD D16).

---

## 5. Identity: the honor system now, keys later

### 5.1 Now (CD D44)

- Every person and model in the workshop has an access level (CD D46, D50). Sign-in records **who they are and what authority they have**.
- A builder declares its name on each request. The clerk checks the name against the registries: the book's `0010` and the band's `NN00` (CD D17, D22). It refuses a name that isn't registered or is revoked (DESIGN.md §7.3, C0).
- The declared name is recorded as `reported`. It isn't proven: it's an honor system.
- There are no secrets to store, and none may appear in a record, prompt or return. Checking writes for secrets is the guardian's job, added later (CD D30, D49).

### 5.2 Later, when security is added

This design is kept ready for that stage. It is not built now.

- **Key id plus secret.** The id goes in records and the secret never does. The server stores only a hash. The secret is shown once, and if lost it's revoked and reissued.
- **Every request** carries the secret. The server finds the name from it, so the server decides who you are (the same rule as `crates/compute/src/identity.rs:5-6`).
- **Revoke** is a new entry. A desk revoke covers everything under it (CD D31).
- **Later still:** device flow (RFC 8628), so a person approves each new machine.
- **Leave:** the plain token file habit (`books/.identities`, `identity.rs:3-4`).

---

## 6. Durability, backup, restart

- **Write rule.** Each accepted write is in the database and synced to disk before the reply, the same as wf's `sync_all` (`src/log.rs:103`). SQLite `synchronous=FULL` in WAL mode does this: https://www.sqlite.org/pragma.html#pragma_synchronous
- **Hash chain.** Each entry holds `prev`, as in wf, so a restored copy can be checked end to end.
- **Backup copy.** An hourly `sqlite3 .backup` (safe while running: https://www.sqlite.org/backup.html) to a second place, off the clerk's own disk. Where is Matthew's call (QUESTIONS.md S2).
- **Restart, sleep or reboot.** On start, the clerk writes a `host-start` entry with the time of the last entry before it. The board shows "clerk down from T1 to T2; times in that gap unknown" (axiom 7). Open sessions stay open.
- **Retries.** A client that got no reply retries with the same request id, and the clerk writes the entry at most once.
- **Lost disk.** Restore the last backup copy. Everything after it is missing, and the board says so. wf logs are untouched, because the clerk never writes them.

---

## 7. How the clerk's state links to wf and SeqAddr

| Holds | Where | Who writes | Authority |
|---|---|---|---|
| registrations, levels, assignments, sessions, heartbeats, reported fields | the clerk's store on Matthew's PC, as SeqAddr pages: registries `0010`, band `NN00`, pass counters `05.NN`, sessions `06.NN` | the clerk only (CD D1) | the clerk |
| claims, returns, checks, close during construction | `pages/<addr>/log.jsonl` in wf | wf only | wf (CD D4) |

- The clerk **reads** wf logs. It never writes a wf page.
- A field that comes from wf names the page, the entry seq and the commit it was read at. It's a link, not a copy (axiom 8).
- There is **no GitHub mirror** (CD D47). Sign-in isn't hosted on GitHub.

---

## 8. UNKNOWN in this file

1. Where the hourly backup copy goes on Matthew's PC (QUESTIONS.md S2).
2. VPS prices when the time comes (all are ESTIMATE as of 2026-11-30).
3. Who patches a VPS, later.
