# Sign-in Phase 1: Matthew's rulings and Q1 hosting research

Written by Prima, Mon Nov 30, 2026, about 3:40 PM EST. Updated about 3:51 PM EST for the Q1 host ruling (t719u–t722u). Updated Tue Dec 1, 2026, about 1:07 PM EST (12:07 PM CST) for Matthew's v16-review rulings (widget t765s3441, 12:03 PM CST / 1:03 PM EST): Q4 construction registration, Q6 kept, Q9 gets a first read-only check, and cloud sign-in on the local test host. Updated Tue Dec 1, 2026, about 1:59 PM EST (12:59 PM CST) for Matthew's v17-review rulings (widget t766s3450, 12:58 PM CST / 1:58 PM EST): a thin per-builder key first, cloud sign-in off until it exists, and the tunnel moved to its own proposal. Follows the Prime review at `docs/checks/SIGNIN-PHASE1-PRIME-REVIEW.md`. Claude's branch is not edited. No host is stood up, and no money is spent.

Claude's questions: `docs/spec/drafts/signin/QUESTIONS.md` on `claude-build/signin-core-2026-11-30` at `f5627346`.

---

## 1. Card 1 rulings (Matthew, t717s3210, 3:36 PM EST)

| Q | Decision |
|---|---|
| **Q1** Host | **Answered (t719u–t722u, 3:41–3:49 PM EST):** prep for [WHC self-managed VPS 2G](https://whc.ca/self-managed-virtual-private-servers/) (about C$18.99/mo, CAD billing, Canadian vendor), pending purchase by Matthew later this week after he talks with his wife. A VPS is preferred because it can do more (clock, shop board later, wf tools, backups, repo mirror). A local home server may come later. **DigitalOcean Toronto is the fallback. Nothing is bought yet.** **Dec 1, 1:03 PM EST (t765s3441):** cloud Groks must be able to sign in. The first server test runs on Matthew's PC when that computer is on. His words: "We can setup it so when my computer is on we test the server there first. So make it so cloud can sign in." A VPS is still later. Nothing is bought yet. **Dec 1, 1:58 PM EST (t766s3450):** build a thin per-builder key first (only a hash is kept, never exported). Cloud sign-in stays off until that thin key exists. This adjusts the 1:03 PM "cloud can sign in" line and the "key store later" ruling for the cloud test only. The full key store stays later. Local testing can go on without the thin key. The tunnel is not part of this ruling: it is its own proposal (S3). Matthew picks the tool, free only, and no account is made without his yes. Prep: `docs/plan/hosting/WHC-VPS-SETUP-PREP.md`. Earlier (3:36 PM) he had asked for the options; research remains in §3–§5. |
| **Q7** One compute vs two writers | **A.** One writer per page, as a temporary named override of `format.md` §1.2. The later goal stays one compute that runs both. Not a new standing law. **Nov 30, about 5:45 PM EST (Prima): proposed resolved by core design, pending seat.** The core design (`docs/design/WORKSHOP-CORE-DESIGN-2026-11-30.md`, proposal, not seated) runs sign-in through the one clerk, which removes this two-writer exception. Until Matthew seats it, ruling A above stands for the local build. |
| **Q4** Who registers and revokes | **For now (testing):** Prima may register slots and revoke keys. **Later:** he authorizes or revokes models from the shop board (see §2). **Dec 1, 1:03 PM EST (t765s3441):** during construction the lead (Prima) may register. Later, an automated compute process will procure more workers if needed. His words: "for now you can we'll want a compute automated process for procuring more workers if needed in the future, but during constrction lead has authority to do it." |
| **Q5** Who may see paths, machines, git emails | **B.** Builders may also see their own paths, machine names, and git emails. Not other builders'. You and Prima still see them all. |
| **Q6** Git mirror | **A.** A lead pulls a redacted export and commits it. The host holds no GitHub write key. **Dec 1, 1:03 PM EST (t765s3441):** Q6 stands. Keep the GitHub mirror. Claude's core-design D47 is overruled. Key hashes never go in the export. **Dec 1, 1:58 PM EST (t766s3450):** the thin per-builder key hash also never goes in the export. |
| **Q8** Later wf passes | **A.** Both later packs: first the wf back-link, then claim refusal only after tests T1–T11 pass. |

Card 2 (Q2, Q3, Q9) is still open.

---

## 2. Shop management / shop board (Matthew, t718u, 3:39 PM EST)

Recorded as a ruling, not as a search result.

Workshop's shop management software is **customer-management software, run like an auto body shop**. It shows the work being done on a **Kanban-style board of pages and work orders**. He can see the model working on a card, **pulled from the sign-in service**.

**For now:** Prima assigns slot names in the prompts. Models punch in and out. Each pack becomes a return tied to that slot.

**Later (Q4):** he authorizes or revokes models from the shop board itself.

This is the long-term GUI Workshop manager he already pointed at in t541u (pages as the cars, 05 passes as the work orders). It is not a separate product we found in the repo, and it is not built yet. The sign-in service is the source of "who is signed in on this card." The shop board is the place he will sit and watch, and later the place he will grant or revoke a slot.

A host for the clock should also be able to serve this board (same machine, same HTTPS), so he is not paying for two always-on boxes. See §5.

---

## 3. What the hosted service needs

From the Phase 1 design (`DESIGN.md`, `RESEARCH.md`), in plain words. Sizes are **ESTIMATE**.

The hosted service is the **source of live work-card state**. wf stays the authority for claims, filed returns, checks, and close. The shop board (later) reads the clock; it does not replace it.

1. **Always on.** The clock has to answer when a cloud builder punches in, and when he opens the board from WHITE01. A host that sleeps or pauses when idle is not a clock.
2. **A long-running program.** The design is **one Rust binary** (`format.md` §5; RESEARCH §3.1 option A) that stays up, plus a TLS front (Caddy or the same idea). It listens for HTTPS. It is not a PHP page that starts per request.
3. **A small durable store.** SQLite in WAL mode on a local disk. Check and reserve are one transaction (`BEGIN IMMEDIATE`). Postgres would also work; the design does not need it yet.
4. **Restart.** `systemd` starts the program on boot and after a crash. Open sessions stay in the file. On start, the service writes a `host-start` entry and the board shows the gap.
5. **Backups.** Each accepted write is on disk before the reply. Hourly `sqlite3 .backup` to a second folder, then copied off the host. A provider backup is a second layer, not the only copy. After a restore, the board says what is missing.
6. **Size (ESTIMATE).** About 10 builder slots, a heartbeat every few minutes, well under 10,000 requests a day. **1 vCPU and 1 GB of RAM** is plenty (512 MB may work; 256 MB is tight). **A few GB of disk** hold the binary, the log, and SQLite; 10–25 GB is ample.
7. **Network.**
   - Inbound: HTTPS (port 443) from his PC, the Linux box, and cloud builders. The board uses the same door.
   - Outbound: HTTPS to GitHub, **read only**, so the service can match a filed wf return. **No GitHub write key on the host** (Q6 A).
8. **SSH, with root or sudo**, so we can install the binary, the systemd unit, the TLS front, and the backup timer. A panel-only shared account is not enough for this.
9. **A timer** (systemd timer or cron) for the hourly backup, and a match poll while any card is "return reported" (ESTIMATE every 60 s; can also live inside the program).
10. **The shop board, later, on the same host.** A Kanban page (static files or a small front) served over the same HTTPS. The board reads the clock. It does not need its own machine in the first build.

Nothing here is stood up in this pass.

---

## 4. What WHC offers (read 2026-11-30, about 3:38 PM EST)

**UNKNOWN which plan he already has.** The notes below are from WHC's public pages, not from his account.

### Shared web hosting (cPanel)

- Product: [Canadian Web Hosting](https://whc.ca/canadian-web-hosting/) — plans such as Go, Pro, Enterprise (and other named tiers on today's page). cPanel, cron, optional SSH, MySQL, and (on some servers) a Node.js app tool behind Passenger. Data centres in Canada; region can be Montreal, Toronto, or Vancouver ([WHC, 9 Apr 2025](https://whc.ca/blog/choose-your-hosting-region-in-canada/)).
- He already pays for this if the idle websites sit on a shared plan, so a static page or a later board hostname might cost **$0 extra**. That is the only real use of shared hosting for us.
- **It cannot run the clock.** WHC's [Acceptable Use Policy](https://whc.ca/legal/aup/) (last modified 1 Oct 2020), §8(a) Shared Web Hosting, says processes may not "be executed continuously as a background process" and may not "be executed for a period longer than 60 consecutive seconds." Shell access is off by default and only turned on after a helpdesk request (§13). Shared accounts also may not use more than 5% of the machine for longer than 60 seconds (§6(a)).
- A cPanel "Node.js App" / Passenger setup, where it exists, is for a request-driven web app, not a Rust daemon we install and restart with systemd, and not a process that must stay up with no incoming request.
- WHC's managed [Performance Cloud](https://whc.ca/performance-cloud/) starts at C$47.49/mo and has **no root**. It is still the wrong shape for this clock.

### VPS (self-managed)

- Product: [Self-Managed VPS](https://whc.ca/self-managed-virtual-private-servers/), servers in Canada, full root, Ubuntu / Debian / AlmaLinux.
- Smallest plan **2G**: 2 vCPU, 2 GB RAM, 25 GB SSD, 1 Gbps, advertised **C$18.99/mo**. The same card also shows **C$22.99** (ESTIMATE: a regular or monthly rate; confirm at checkout). Larger plans 4G C$32.99, 8G C$58.99, 16G C$97.99 /mo.
- This **can** run the clock: our Rust binary, SQLite, systemd, Caddy, hourly backup, and later the shop board on the same box. 2G is more than the load needs, but it is their smallest VPS.
- Backups: VPS customers "are responsible for backing up their own data"; a managed external backup (JetBackup, daily, 14 days by default) is "at additional cost" ([AUP §5(b)](https://whc.ca/legal/aup/); [VPS page](https://whc.ca/self-managed-virtual-private-servers/)). The add-on price is **UNKNOWN** until the cart is opened. We would still keep our own hourly off-host copy.
- Region: shared hosting can pick Toronto. **UNKNOWN** whether a new VPS offers the same Montreal / Toronto / Vancouver picker. Ask at checkout, or ask support. Toronto is the right ask (he is in America/Toronto).
- Managed VPS plans with cPanel included start much higher (Edge C$59.98/mo on the [VPS page](https://whc.ca/canadian-virtual-private-servers/)). We do not need that for this load.

### What he can check in his WHC Client Area

1. The **plan name** (Go, Pro, Enterprise, Beast, a VPS name, or something else).
2. Whether it is **shared web hosting** or a **VPS**.
3. The **server region** (Montreal, Toronto, or Vancouver).
4. Whether **SSH** is already on.
5. Whether **Setup Node.js App** (or Passenger) appears in cPanel — useful only as a clue, not as a way to run this clock.
6. Which **domain names** are on the account (a later board hostname could use one).
7. Whether any **VPS** is already on the account, idle.

---

## 5. Options and recommended default

Prices are **ESTIMATE** where marked. Sources read 2026-11-30. Confirm on the vendor page before any signup. No signup from this file.

| | Option | Can it run the clock? | Shop board | Rough monthly cost | Notes |
|---|---|---|---|---|---|
| **A** | His existing WHC **shared** plan | **No.** AUP forbids a continuous background process and caps a process at 60 seconds. | A later **static or read-only** board page, or a hostname, if he already has a domain. Not the live clock. | **$0 extra** if the idle sites already pay for the plan. | Fine as a complement. Not a host for the service. |
| **B** | WHC **self-managed VPS 2G**, Toronto if offered | **Yes.** Root, Ubuntu/Debian, systemd, our Rust binary, SQLite, Caddy. | **Yes, on the same box.** One HTTPS door for the clock and the board. | **C$18.99/mo** advertised (C$22.99 also on the card; confirm). External backup add-on price UNKNOWN. | One Canadian vendor he already uses, billed in CAD. More than we need, and more than C. |
| **C** | **DigitalOcean Toronto**, small droplet (Claude's earlier default) | **Yes.** Same shape: one Rust program, SQLite, systemd, Caddy. | **Yes, on the same box.** | **~$7 USD/mo** ESTIMATE ($6 1 GB droplet + $1.20 weekly backup), from RESEARCH.md sources: https://www.digitalocean.com/pricing/droplets (read 2026-11-30). | Closest city to him. Tight budget. A new vendor and a USD bill. |
| **D** | **Fly.io** or **Cloudflare** | Fly.io: yes, same binary on a volume. Cloudflare: the clock would be a Durable Object (JS/TS or Rust-to-Wasm), not our Rust binary as-is. | Fly.io: yes, on the same app. Cloudflare: the board is easy; the clock is a different stack. | Fly.io **~$3–4 USD/mo** ESTIMATE. Cloudflare **$5 USD/mo** minimum. Sources in RESEARCH.md: https://fly.io/docs/about/pricing/ ; https://developers.cloudflare.com/durable-objects/platform/pricing/ (read 2026-11-30). | Cheapest always-on. Fly.io volumes sit on one host (restore from snapshot if that host dies). Cloudflare is least upkeep, more lock-in. |

**Recommended default: C, a small DigitalOcean droplet in Toronto**, and use his existing WHC shared plan later only if we want a public hostname or a read-only board copy.

Why C:
- The clock and the shop board should live on **one small VPS we control**. A and a Cloudflare-only setup do not give us that in the shape the design already wrote (one Rust program, SQLite, systemd).
- The load is tiny. We do not need 2 vCPU / 2 GB. Tight budget was part of the work order (t708u).
- Toronto is his timezone and his city.
- B is the right pick if he would rather keep **one Canadian vendor and a CAD bill** and is fine paying about C$19 a month. It fully meets the need. It is just more than we need.
- A is useful only as a front door or a mirror, never as the live clock.

He still picks. Nothing is signed up.

**Q1 ruling (t719u–t722u, 3:41–3:49 PM EST):** He prefers a VPS because it can do more (clock, shop board later, wf tools, backups, repo mirror). After comparing prices in CAD, he chose to **prep for option B**, the WHC self-managed VPS 2G (about C$18.99/mo, CAD billing, Canadian vendor). He will talk with his wife and set up hosting himself later this week. A local home server may come later when it makes more sense. **Nothing is bought yet.** Option C, DigitalOcean Toronto, is kept as a fallback. Checkout prep: `docs/plan/hosting/WHC-VPS-SETUP-PREP.md`.

---

## 6. What is still open

- Q1 is answered as a prep-for ruling. Purchase is pending, by Matthew, later this week. Nothing is bought. **Dec 1, t765s3441:** the first server test runs on Matthew's PC when it is on, and cloud Groks must be able to sign in. **Dec 1, t766s3450:** cloud sign-in stays off until a thin per-builder key exists (only a hash is kept, never exported). This adjusts "key store later" for the cloud test only. The tunnel is a separate proposal (S3): Matthew picks the tool, free only, and no account is made without his yes.
- Card 2: Q2 (one slot name), Q3 (page band), Q9 (secret-pattern list). **Dec 1, t765s3441:** Q9 still needs the pattern list, and one read-only secret check must run before the clerk's first write. The full scan stays the guardian's job later.
- Q3 is also the core design's "where do the template book and slot pages live" question. Prima's proposal is in that file's "Prima notes". Still Matthew's call.
- Q7: proposed resolved by the core design, pending seat (see the Q7 row in §1).
- UNKNOWN, to confirm at checkout: billed price and term (C$18.99 vs C$22.99); whether Ubuntu 24.04 LTS is listed; whether the OS-only 2G cart offers a Toronto region; the External Backups add-on price; whether checkout accepts a public SSH key; the SSH port on a new self-managed 2G (WHC Cloud/Dedicated help says 2243, not 22).
