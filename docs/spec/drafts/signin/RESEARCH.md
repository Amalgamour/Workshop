# DRAFT — Core sign-in: research

**DRAFT. Not seated.** Phase 1 of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (cited below as WO).
Builder: Claude. Base: `prima/build` at `35cc5d31ac8a0464537602e3b2e38f98a4447e02`.
Nothing here was signed up for, stood up or paid for (WO §4).
Every price is an **ESTIMATE** from public pages read on 2026-11-30. Prices move; Matthew should check the vendor's own page before picking.
A guess is marked **UNKNOWN**.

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
| Compute model | One compute owns the books. Writes are proposals. Only the compute writes. | `docs/spec/format.md` §1.2, §3.1, §4.1 | The service is the first piece of "the compute" that runs off one machine. See DESIGN.md §9 for the conflict this raises. |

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

## 3. Hosting options

Need: always on; one small writer; strong order for assign; durable; cheap; reachable from Matthew's PC (WHITE01), the Linux box, and cloud builders (Cursor VMs).
Load: about 10 builder slots, a heartbeat every few minutes. ESTIMATE: well under 10,000 requests a day. Any option below is big enough.

### 3.1 Options

| | Option | What runs | Rough monthly cost (ESTIMATE, USD) | Check + reserve in one step | Restart and durability | Notes |
|---|---|---|---|---|---|---|
| **A** | **Small Linux VPS** (DigitalOcean Basic, Toronto region; or Hetzner CX23, US region) | One Rust binary + SQLite (WAL) + a TLS proxy (Caddy) | DO: $6 droplet (1 GB) + $1.20 weekly backup = **~$7**. Hetzner CX23: about €5.5-6 incl. IPv4, **~$7**. Off-host backup copy: $0-1 (§6). | Yes: SQLite `BEGIN IMMEDIATE` makes one writer at a time | Disk survives reboot. Provider backup weekly; our own backup hourly (§6) | Rust fits `format.md` §5 ("Compute: Rust"). Matthew or Prima patches the OS (UNKNOWN who). |
| **B** | **Fly.io** one machine + volume | Same binary and SQLite on a Fly volume | shared-cpu-1x 256 MB $2.19 + 1 GB volume ~$0.15 + snapshots ~$0-1 = **~$3-4** | Yes, same as A | A volume lives on one host. If that host dies, restore from snapshot (daily by default, UNKNOWN retention on today's plan) | Cheapest always-on. Prices changed Oct 1, 2026; free allowance is legacy only. |
| **C** | **Cloudflare Workers + one Durable Object (SQLite)** | JS/TS or Rust-to-Wasm on Workers; the clock is one Durable Object | **$5** minimum (Workers Paid); our load fits the included usage | Yes: one Durable Object runs one request at a time, so check and reserve are naturally one step | Platform-managed storage; no server to patch; point-in-time restore is offered (UNKNOWN on our plan) | Least ops. Code is tied to Cloudflare's runtime (lock-in). Rust only via Wasm. |
| D | Matthew's PC (WHITE01) + a tunnel | Same binary on Windows | **$0** | Yes | Down whenever the PC sleeps or reboots | Fails t708u ("host and run this so it starts to hold work for us"). Fine as a dev copy only. |
| E | Free managed database (Supabase / Neon free tiers) + a free app host | Postgres + app | **$0** | Yes (Postgres transactions) | Free tiers pause when idle (UNKNOWN exact rule in Nov 2026) | A paused clock is not a clock. Leave. |

Sources (read 2026-11-30, via search snippets; confirm on vendor pages):
- DigitalOcean droplets and backups (20% of droplet price weekly): https://www.digitalocean.com/pricing/droplets
- Hetzner cost-optimized cloud (CX23; June 2026 increase): https://www.hetzner.com/cloud/cost-optimized ; https://betterstack.com/community/guides/web-servers/hetzner-cloud-review/
- Fly.io 2026 pricing update: https://fly.io/pricing-update/ ; https://fly.io/docs/about/pricing/
- Cloudflare Durable Objects pricing and SQLite storage billing: https://developers.cloudflare.com/durable-objects/platform/pricing/ ; https://developers.cloudflare.com/changelog/2026-01-07-durable-objects-sqlite-storage-billing

Other costs for every option except D:
- A domain name for TLS: ESTIMATE $10-15 a year. UNKNOWN whether Matthew already owns one. Without one, A and B can use the provider's own hostname (Fly gives `*.fly.dev`; a VPS needs a domain or a tunnel).

### 3.2 Default: **A, a small Linux VPS** (DigitalOcean Toronto, ~$7 a month)

Why:
- **One Rust program, our own code.** `format.md` §5 says the compute is Rust. A and B run it as-is. C needs Wasm or another language.
- **Check and reserve in one step** is a plain SQLite transaction. Easy to test the same way on Windows and Linux (TEST-PLAN.md).
- **Restart is boring.** A disk that survives reboot; systemd restarts the program; open intervals are still in the file.
- **No lock-in.** The same binary moves to B, to the Linux box, or to Matthew's PC.
- **Toronto** is close to Matthew (America/Toronto). Latency is not a real issue for this load, so this is a small reason.
- Why not B, which is cheaper: one host per volume plus a pricing model that changed twice in 2026. The $3-4 saving is small next to a lost clock. B is a good second choice.
- Why not C: lowest ops and a natural one-at-a-time writer, but tied to one vendor's runtime, and not Rust-native. Pick C if Matthew wants nobody patching a server.

Matthew picks (QUESTIONS.md Q1). Nothing is signed up.

---

## 4. How a model reaches it

- **HTTPS + JSON.** Every builder already has `curl` (Windows 10 ships `curl.exe`; Linux and Cursor VMs have `curl`). A thin client command can come later (a `wf punch` or a separate small binary; DESIGN.md §11).
- **From Matthew's PC:** direct HTTPS out. Nothing to open inbound.
- **From the Linux box and cloud VMs:** the same. Outbound HTTPS is the only need. UNKNOWN: whether the box allows outbound HTTPS to a new host (catch history mentions a network setting for Codex's lab, `WORKER-ROLES.md:10`).
- **The key** is read from an environment variable set outside the repo and outside the prompt (§5). The prompt names the variable, never the value.

---

## 5. Auth without leaking tokens

1. **A person registers a slot** (for example `grok-4`). Axiom 1: a slot is granted.
2. **The service issues a key**: a public **key id** (for example `k_7Q2M`) and a random secret. The secret is shown **once**, to the person who asked.
3. **The server stores** the key id, the slot, who issued it, when, and **sha256 of the secret**. Never the secret.
4. **The person puts the secret** where only that builder's shell can read it:
   - Windows: a user environment variable or Windows Credential Manager on WHITE01, per folder (UNKNOWN which Matthew prefers).
   - Cloud VM: the platform's secret store (Cursor offers secrets for cloud agents; UNKNOWN exact name of the setting).
   - Never in the repo, a prompt, a pack, a return, a commit, `WF_AS`, a board, or a log.
5. **Every request** sends `Authorization: Bearer <secret>`. The server hashes it and finds the slot. **The server decides who you are.** A `slot` field in the body is ignored (same rule as `identity.rs:5-6`).
6. **Records hold the key id only.** The service's own request log drops the `Authorization` header before it writes anything.
7. **Revoke.** A person (or Prima as the person's proxy, if Matthew allows: QUESTIONS.md Q4) marks a key id revoked. It is a new log entry with who, when (server time), and why. From that instant the key is refused.
8. **Lost credential.** Revoke the key id, issue a new one, and set it in that slot's environment. Records made with the old key after the reported loss time are **flagged**, not deleted (axiom 6).
9. **Key rotation.** Each slot may hold two live keys at once, so a new key can be set before the old one is revoked.
10. **Later (stronger).** Device flow (RFC 8628) so a person approves each new machine. Short-lived session tokens traded from the long key (RFC 8693).

**Two slots on one machine.** Grok-4 used Grok-3's `wf.exe` (WO §1 evidence 2). A key in a shared user environment could be used by the wrong folder too. A per-folder variable lowers that risk. It does not remove it. That is why folder stays **reported** (DESIGN.md §3).

---

## 6. Durability, backup, restart

- **Write rule.** Each accepted write is in the database and synced to disk before the reply. Same rule as wf's `sync_all` (`src/log.rs:103`). SQLite `synchronous=FULL` in WAL mode does this: https://www.sqlite.org/pragma.html#pragma_synchronous
- **Hash chain.** Each service entry holds `prev`, like wf. A restored copy can be checked end to end.
- **Backups.**
  - Hourly: `sqlite3 .backup` (safe while running: https://www.sqlite.org/backup.html) to a second folder, then copied off the host. UNKNOWN target. Options: Matthew's PC pulls it over SSH on a schedule ($0); a small object store bucket (ESTIMATE $0-1 a month at this size).
  - Provider backup weekly (option A) as a second layer.
  - Continuous replication (Litestream, https://litestream.io/) is a later step if hourly is not enough.
- **Host restart.**
  - systemd restarts the program. Open intervals are still open in the file.
  - On start, the service writes a `host-start` entry with server time and the time of the last entry before it. The board shows "host down from T1 to T2; times in that gap are unknown" (axiom 7: unknown stays unknown).
  - Clients that got no reply retry with the **same request id**. The server returns the first answer if it already wrote it, or writes it once if it did not.
- **Lost host (disk gone).** Restore the last backup. Everything after it is missing. The board says so. wf logs are untouched, because the service never writes them.

---

## 7. How hosted state links to wf and SeqAddr

| Holds | Where | Who writes | Who is authority |
|---|---|---|---|
| Live work-card state: slots, keys (hashed), assignments, punch intervals, heartbeats, reported fields | the hosted service | the service only | **the service** (t709u) |
| Claims, filed returns, checks, signoff, close | `pages/<addr>/log.jsonl` on GitHub and local folders | wf only | **wf** (t709u; WO §1 evidence 4) |
| Mirror of the work-card log (redacted) | a git branch or files (QUESTIONS.md Q6) | the service, or a lead who pulls | a **record**, never the live source |

Rules:
- The service **reads** wf logs from origin. It **never writes** a wf page (WO §4; out of scope; and t709u).
- A work-card field that comes from wf names the page, the entry seq, and the commit it was read at. A link, not a copy (axiom 8).
- The mirror is not authority. If the mirror and the service differ, the service wins for live state; the difference is a finding.
- In SeqAddr terms, each builder slot is a page and each assignment is a counter on it (DESIGN.md §2). The service is the compute for those pages only.

---

## 8. UNKNOWN in this file

1. Current vendor prices (all are ESTIMATE from search snippets on 2026-11-30).
2. Whether Matthew owns a domain.
3. Whether the Linux box allows outbound HTTPS to a new host.
4. Where hourly backups go off-host.
5. Which secret store Matthew prefers on WHITE01 and in Cursor.
6. Fly volume snapshot retention and Cloudflare restore on the plans we would buy.
7. Who patches a VPS.
