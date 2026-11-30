# DRAFT — Core sign-in: questions for Matthew

**DRAFT.** Phase 1 of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (WO).
Each question has options, a recommended **default**, and the why (t189u).
A 👍 on the whole file means "take every default".
WO §7 Q1 is settled. WO Q2-Q5 defaults are kept as written there; Q1 and Q5 below only add detail to WO Q4 and Q5.

Why this file exists: axiom 1. These are choices only a person can grant. Axiom 7: until answered, each stays missing, and the design works around it.

---

### Q1. Which host? (WO Q4)

- **A (default): small Linux VPS, DigitalOcean Toronto, about $7 a month** (ESTIMATE; $6 droplet + $1.20 weekly backup). One Rust binary + SQLite.
- B: Fly.io, one machine + volume, about $3-4 a month (ESTIMATE).
- C: Cloudflare Workers + one Durable Object, $5 a month minimum (ESTIMATE).
- Why A: our own Rust program (`format.md` §5), check-and-reserve is one plain SQLite transaction, restart is simple, no lock-in, near Toronto. B is cheaper but has one host per volume and changed prices twice in 2026. C needs no server patching but ties us to one runtime. Details: RESEARCH.md §3. Nobody signs up until you pick.

### Q2. Is a slot's wf name the slot name?

- **A (default): yes, one name.** The slot page title (for example `grok-4`) is what the builder sets as `WF_AS`. Case is kept as wf has it today (`Grok-4`), and the match ignores case. UNKNOWN whether you want lowercase everywhere (`identity.rs:23-24` requires lowercase).
- B: a mapping table from slot to wf name.
- Why A: one name is one fact. A map is a second place that can drift (axiom 2).

### Q3. Where do slot pages and the work-card template live?

- **A (default): leave the band open**, like `IDENTITY.md` §5 did for templates. Build the first version with test addresses on a scratch book, marked draft.
- B: you name a band now (a hundreds digit in a Stage book, or a desk-level book).
- Why A: only N0, N4 and N7 are named today (STAGE-PAGE-SPACES §2). Picking a band is your ruling (axiom 1), and nothing in Phase 1 needs it.

### Q4. Who may register a slot and revoke a key?

- **A (default): you register; you or Prima (as your proxy, recorded as proxy) may revoke.**
- B: only you, for both.
- C: Prima may also register.
- Why A: registering a worker is granting authority (axiom 1), so it stays yours. Revoking is a safety act that should be fast; Prima already acts as your proxy under construction (t641u), and the record names the proxy.

### Q5. Who may see local paths, machine names, IPs and git identities?

- **A (default): you and Prima only.** Builders and the mirror see slot, states, times, wf links and trust marks.
- B: every signed-in slot sees everything.
- C: only you.
- Why A: a path can hold a user name and an email is personal. A handoff needs neither. Prima needs them to catch wrong folders and wrong authors (catch 11, catch 13, the Nov 30 folder check).

### Q6. Where does the mirror go?

- **A (default): a lead pulls a redacted export** (no paths, no IPs, no emails, no secrets) on request and commits it by path to a branch Prima names. The service holds no write key to GitHub.
- B: the service pushes the export itself to a `clock` branch, with a token scoped to the repo.
- C: no mirror yet.
- Why A: a GitHub write key on the host is a new secret that could write `pages/`. Pulling keeps the service read-only toward the repo, which also makes T4 (no wf writes) easy to prove.

### Q7. Two writers versus "one compute" (`format.md` §1.2)

- **A (default): read it as one writer per page for now.** The service writes only slot pages and the work-card template; wf writes only wf pages. Later, one compute runs both. Record this as a named override of `format.md` §1.2 for the construction stage.
- B: no service writes until wf moves into the compute.
- Why A: B blocks t708u ("host and run this so it starts to hold work for us"). A keeps one writer per page, which is the part of §1.2 that stops forks. A named override is what axiom 2 asks for. The same override would cover KINDS §3 (a client-reported SHA-shaped answer, DESIGN.md §2.3) and the new `trust:` line.

### Q8. Later wf changes (after the build proves the clock)

- **A (default): two small wf passes, packed later by Prima:** (1) `claim` and `return` carry the slot page and session counter, so wf writes the back-link (fixes `7.8`, DESIGN.md §2.2); (2) WO Q2's refusal of a claim without a session, only after T1-T11 pass.
- B: one combined pass.
- Why A: each is small and can be checked alone (axiom 9). The refusal must wait until the clock is proven, so a wrong clock cannot stop the shop (WO Q2 why).

### Q9. Secret scan on reported fields

- **A (default): a short pattern list** (known key prefixes such as `ghp_`, `github_pat_`, `sk-`, `xai-`; long random strings in a path), refuse on match.
- B: no scan in the first build.
- Why A: the cost is small and a leak cannot be taken back. It matches the secret rule raised in the guardian review (F8).
