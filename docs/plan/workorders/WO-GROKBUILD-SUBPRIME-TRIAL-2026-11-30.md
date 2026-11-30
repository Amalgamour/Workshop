# Work order: Grok Build local sub-prime trial, and a prime handbook branch

state: work order. Not a pack. Not law. No trial has started. No branch has been created.
made: Mon Nov 30, 2026, about 5:10 PM EST, by Prima.
source: Matthew, t735u (5:03 PM EST), trial Grok Build locally as a sub-prime; t736u (5:04 PM EST), plan a prime branch that tells an incoming lead how the work runs. Earlier today t714u/t715u: Cursor rebranded to Grok Build; he said no changes that day.
lead: Prima. This page is a plan only. Matthew reviews it before anything is installed, branched, or started.

This page follows the shape of `docs/plan/workorders/WO-MODEL-SIGNIN-2026-11-30.md` (t706u).

---

## 1. Why

Matthew (t735u, 5:03 PM EST):

> I want to see if I can get cursor or grok build as it now is. How well it can run locally as a sub-prime. So you don't have to do all the work and mostly do timing and coordination and can take over if we have extra usage for our Weekend burn.

And (t736u, 5:04 PM EST):

> plan a prime branch, that tells an incoming lead model how the work [runs] and how to operate, so I can get it to do more with the grok builders.

Today Cursor became Grok Build ([official post](https://grok.com/news/cursor-is-now-grok-build); [@build on X](https://x.com/build)). The product is the same local coding app, under a new name, with a new Agents Window and a companion TUI. Matthew wants to try that app, as it is now, running on his Windows PC as a sub-prime under Prima.

The gap is the same one the builder board recorded at 5:05 PM EST: Prima has been planning and holding work instead of handing Matthew ready prompts, and Grok-3 sat idle all day (catch 70, t733u). A local sub-prime would read the board, assess ready packs, write the builder prompts, and draft checks. Prima would keep timing, coordination, final review, and takeover, and would step in when extra weekly usage is available (the weekend burn).

A new lead cannot do that from memory. It needs a dedicated prime branch that says how Workshop runs and how a lead operates, so Matthew can point an incoming model at it and get more work out of the Grok builders.

This work order plans both. It does not start the trial, and it does not create the handbook branch.

---

## 2. Goal

**Trial.** Grok Build runs locally on Matthew's PC (WHITE01) as a sub-prime under Prima. In a short measured session it reads the builder board (`docs/plan/BUILDER-BOARD.md`, live on `prima/build`), checks which packs are ready, assesses and assigns work to Grok-3, Grok-4, and Grok-5, writes the code-box prompts, reviews returns, and drafts checks. Prima keeps timing and coordination, does the final review, and can take over. Only Prime closes passes and runs `publish-pack`.

**Handbook.** A dedicated branch, proposed name `prime/handbook`, holds a lead-model handbook: an `AGENTS.md` entry point and the operating pages a new lead needs. Plan only in this work order. The branch is not created from this commit.

The two fit together: the handbook is what an incoming lead, including this Grok Build sub-prime, reads before it acts. The trial is how we measure whether Grok Build, as it is today, can follow that handbook locally.

---

## 3. MVP (the first trial session)

One supervised session on Matthew's PC. The sub-prime:

1. Opens the Workshop repo and follows the draft `AGENTS.md` in §8 (and, once it exists, the handbook on `prime/handbook`).
2. Reads the live builder board and the wf logs it cites, not its memory.
3. Writes a **ready-pack list**: what is ready to run now, who should get it, and why; or, if nothing is ready, what has to happen first (t734u). It does not invent a ready pack.
4. Writes **paste-ready builder prompts** for every pack that is actually ready, in the same turn (t733u). If none are ready, it writes the Checker-1 or Prima next-step prompt instead, still in that turn.
5. **Drafts one check** of a returned pack (the board at 5:05 PM EST had 0424.05.02 / P3 waiting on Prima's check). The draft cites evidence. It does not close, and it does not claim the tests were run if they were not.
6. Stops and hands the list, the prompts, and the draft check to Prima.

Prima reviews all three before anything is issued, pasted to a builder, or closed. That is the whole MVP. Weekend-burn mode is defined in §6 and waits until this session passes, unless Matthew says otherwise.

Not in this MVP: packing or issuing, closing a pass, `publish-pack`, creating `prime/handbook` or `subprime/...` from this commit, buying hosting, unattended overnight runs, or the sub-prime becoming book Prime.

---

## 4. Authority limits

These are standing rules for the trial and for any later sub-prime or incoming lead. They are also the spine of the handbook in §10.

### 4.1 Roles (who may do what)

- **Matthew** holds authority and grants it on (axiom 1). He reviews this page, signs into Grok Build on his PC, and pastes prompts. He does not run wf commands (t642u). Prima and workers do the setup where they can.
- **Prima** is the lead this trial reports to. Prima keeps timing and coordination, does final review, and can take over. Prima runs Matthew's person-only wf steps as proxy.
- **Only Prime** closes passes and runs `publish-pack` (t679). The sub-prime does not close, pack, issue, or publish.
- **A sub-lead / sub-prime** works only in its own branch and reports to Prima (t622u). It does not work on `main`, does not merge, and does not write Prima's commits.
- **Checker-1** builds packs when a builder can start that day (catch 69). It does not build service code and does not check the packs it built (axiom 9; sign-in WO).
- **Grok-3, Grok-4, and Grok-5** are Prima's builders, on `grok3/...`, `grok4/...`, and `grok5/...`. A checker who did not build the pack runs its tests.
- **Grok-1 and Grok-2** stay linked to Codex (t645u). This trial does not reassign them.
- **Claude never writes our code** (t724u). Claude's designs, if used, are input ideas only. The sub-prime does not send implementation work to Claude, and it does not pick a Claude model to write Workshop code.
- **No builder checks its own work** (axiom 9). The sub-prime may *draft* a check; a different viewer (Prima, or a named checker) must actually accept it. The sub-prime does not check work it built.

### 4.2 Safety rules (verbatim)

These are copied as they are used on packs and work orders. A lead does not weaken them.

- Stage by path only (never `add -A`, never `add .`, never `commit -a`).
- Push only to the granted branch, never merge into `main`, never force push.
- Never print, copy, or commit a token, password, or key.

### 4.3 New rules today

- **Pack only when a builder can start that day** (catch 69, t731u). Everything else waits as a plan in the queue, not as an issued pack.
- **Every ready pack's prompt goes to Matthew in the same turn** (t733u, catch 70). A pack that is ready and has no prompt in Matthew's hands is a miss.

### 4.4 Inherited sub-lead rule

`docs/plan/SUB-LEADS.md` (t560u, t622u) already says a sub-lead runs its own track, reports to Prima, drafts Grok prompts for Prima to hand out, and does not pack a worker's name itself, break a lock, or override a lockout. This trial inherits that and writes only the difference (axiom 2): the sub-prime is Grok Build running locally, Claude is not a code-writing sub-lead, and prompts must reach Matthew in the same turn.

---

## 5. Grok Build as it is today (researched Mon Nov 30, 2026)

Facts below are from official pages opened for this work order. Vendor pages change. Please re-check them before buying, upgrading, or turning on spend. Where a fact is not shown, it is marked **UNKNOWN**.

### 5.1 What changed today

- Official post: [Cursor is now Grok Build](https://grok.com/news/cursor-is-now-grok-build) (30 Nov 2026). Cursor becomes the Grok Build desktop app. The Grok Build TUI is the companion terminal product, now with Cursor's agent harness and third-party models. The post says the core app experience is unchanged: the IDE, agent sessions, and third-party models work as they did before.
- The Agents Window was rewritten: it loads faster, uses less memory, and is described as 3x more responsive. It is in open beta, with a broader rollout "in the coming weeks."
- Starting **December 7**, `@Cursor` in Slack, GitHub, Linear, Jira, and other apps becomes `@Build`. Command-line and API automations that call `agent` keep working as written.
- Brand family named in the post: Grok (chat), Grok Build (coding app), Grok Bot (teammates), Grok API, Grok Origin (agent-first repo).

### 5.2 Surfaces: IDE, desktop agent, and CLI

| Surface | What it is | Official docs |
|---|---|---|
| Desktop app / IDE | The former Cursor desktop app, now Grok Build. The classic editor remains, with VS Code extensions. | [Agents Window](https://docs.grok.com/build/agents-window/agent/agents-window) |
| Agents Window | Agent-first workspace: local machine, cloud, and remote SSH, plus parallel agents, diffs, and worktrees. Open with Ctrl+Shift+P, "Open Agents Window." | same |
| Grok Build TUI (`grok`) | Terminal UI and headless CLI. Install on Mac/Linux with the install script; on Windows use PowerShell, Git Bash, or WSL. | [Terminal UI](https://docs.grok.com/build/overview), [CLI reference](https://docs.grok.com/build/cli/reference) |
| Web | Cloud agents and Projects in the browser, on the same foundation as the new Agents Window. | official post; [Cloud Agents](https://docs.grok.com/build/agents-window/cloud-agent) |
| iOS app | Direct cloud and local-via-Remote-Control agents from iPhone or iPad. Needs iOS / iPadOS 26. Android is planned. | [Grok Build for iOS](https://docs.grok.com/build/agents-window/cloud-agent/mobile) |

TUI install (from the docs; Matthew does not have to run this for the MVP if the desktop app is already on the PC):

- Mac/Linux: `curl -fsSL https://x.ai/cli/install.sh | bash`
- Windows PowerShell: `irm https://x.ai/cli/install.ps1 | iex`
- Sign in: browser on his own machine (`grok`); device code on SSH (`grok login --device-auth`); API key only for CI or scripts (`XAI_API_KEY`). Never paste a key into chat.
- Headless: `grok -p "..."`. Resume: `grok --resume` or `grok -c`. `grok inspect` lists the rules files it found. `grok models` lists models. In a session, `/usage` shows credit usage.

**Default for this trial:** the Grok Build desktop app, Agents Window, on WHITE01. That is "Grok Build as it now is." The TUI is optional, useful later for headless or `/loop` weekend checks. Cloud Agents are not the local sub-prime, though they can be a later unattended path on plans that include them.

### 5.3 Models

From [Models & pricing](https://docs.grok.com/build/agents-window/models-and-pricing) and [Usage and limits](https://docs.grok.com/build/agents-window/help/models-and-usage/usage-limits):

- **Included in the weekly pool** (first-party): Grok 4.7, Grok 4.6, Grok 4.5, and Composer 2.5.
- **Third-party** (Claude, Gemini, and others): not in the pool. On Premium and above they bill at API list price from prepaid credit, from the first request. Plus and Free do not include third-party models.
- Plus uses included models at fixed settings (Fast off, medium effort, Grok 4.7 at the 256k window). No Auto, Cloud Agents, Automations, Bugbot, Origin, third-party models, or user API keys.
- **Default model for the sub-prime:** Grok 4.7, an included first-party model. Not a Claude model (t724u). Not a third-party model, so the trial does not spend prepaid credit.

### 5.4 Rules files (`AGENTS.md` and friends)

- **TUI** ([AGENTS.md / project rules](https://docs.grok.com/build/features/project-rules), updated Nov 23, 2026): loads `AGENTS.md`, `Agents.md`, `AGENT.md`, `CLAUDE.md`, `Claude.md`, and `CLAUDE.local.md`, plus every `*.md` in `.grok/rules/`, from `~/.grok/` then from the repo root down to the working directory. Deeper files win on conflicts. Files ignored by `.gitignore` are skipped. `.claude/rules/` and `.cursor/rules/` are read only for plain `*.md` sitting directly in those folders. **`.mdc` files are not loaded.** Cursor project rules written as `.mdc` produce no TUI rules unless they are copied into `.grok/rules/` as `*.md` or into `AGENTS.md`. `grok inspect` lists what was found.
- **Agents Window** ([Rules](https://docs.grok.com/build/agents-window/help/customization/rules)): `AGENTS.md` at the repo root is picked up automatically. For more control, project rules live in `.cursor/rules/*.mdc` (Always / Intelligently / Specific Files / Manually). User rules in Settings sync with the account. Machine-local user rules can also live in `~/.cursor/rules`.

For this trial, the operating rules go in an `AGENTS.md` the app will actually load (draft in §8). We do not rely on `.mdc` files, so the same text works in the Agents Window and in the TUI.

### 5.5 Background, long-running, and "leave it running"

- TUI background tasks ([docs](https://docs.grok.com/build/features/background-tasks)): commands, subagents, and monitors can run while the chat continues. `/loop 5m ...` repeats a prompt (minimum 60 seconds, expires after 7 days, at most 50 scheduled tasks). Sessions are saved under `~/.grok/sessions/` ([Sessions](https://docs.grok.com/build/features/sessions)).
- Official post: "Agents over SSH now keep working, even with your laptop closed." And: start a session on the laptop and keep steering it from the Grok Build mobile app; commands, file edits, and tests still run on the machine.
- Docs are more precise for **Remote Control** ([iOS / Remote Control](https://docs.grok.com/build/agents-window/cloud-agent/mobile)): the agent loop moves to the cloud, but tool calls stay on the computer, so **the computer must stay awake and online**. There is a "Keep this computer awake" setting. Remote Control needs Grok Build 3.9.8 or later, Cloud Agents access (Premium and above, or listed legacy plans), and is only in the Agents Window. It is not available if privacy settings disable cloud data storage.
- **Cloud Agents** run on isolated VMs and can finish after the laptop is closed. That is not local execution. They need Premium or higher (or a listed legacy plan).
- **Computer use** (drive desktop apps, local or cloud) is documented; the self-hosted worker flag examples still show `cursor-agent worker --computer-use`. The same page says `grok worker` does not always accept those flags. **UNKNOWN** whether a renamed `grok` worker flag is complete as of today.

For a **local** sub-prime on WHITE01, unattended weekend work needs the PC awake and online, or a later always-on host (the planned whc.ca VPS is not part of this trial). Closing the lid is not enough unless work was handed to a Cloud Agent or to an SSH host that stays up.

### 5.6 Usage, pricing, and the weekend burn

From [The X Subscription pricing](https://docs.grok.com/x-subscription/pricing), [x.ai/pricing](https://x.ai/pricing), [Models & pricing](https://docs.grok.com/build/agents-window/models-and-pricing), and [Usage and limits](https://docs.grok.com/build/agents-window/help/models-and-usage/usage-limits). List prices below exclude tax. Please check the live pages.

| Plan | List price | Included usage | Notes that matter here |
|---|---|---|---|
| Free | $0 | Limited | Not enough for this trial. |
| Plus | $8/mo ($80/yr) | Base weekly pool | Included models only. No Cloud Agents, no Remote Control, no Grok Bot, no third-party models. |
| Premium | $30/mo ($300/yr) | 4x Plus | Adds Grok Bot, Cloud Agents, Automations, Origin, Bugbot, third-party at list price from prepaid credit. |
| Super | $100/mo ($1000/yr) | 15x Plus | Priority at peak times. |
| Ultra | $200/mo ($2000/yr) | 50x Plus | Earliest access. |

- Paid plans include **one weekly pool** for included models, **shared** across Grok, Grok Build (desktop and TUI), Cloud Agents, Grok Bot, and the Grok apps. Different models draw at different rates.
- **Unused included usage does not roll over.** That is why a weekend burn (and the earlier Wednesday-night burn, t471u) makes sense: use what remains before the weekly reset, or it is lost.
- The next reset date is shown under Usage at [grok.com/dashboard/usage](https://grok.com/dashboard/usage) and in editor settings. **UNKNOWN:** Matthew's plan tier, remaining pool, and reset weekday. Older Workshop notes mention a roughly $100/month Grok plan; Super is $100/month, but he may still be on a legacy plan. Legacy plans (Pro, Pro+, Ultra, Start, older Teams seats) still work, with two monthly pools. **Default:** do not guess the tier. Check the dashboard before a weekend burn. Use only included first-party models. Do not turn on Auto Top-up for this trial. Do not use third-party models.
- When the weekly pool runs out: wait for the reset, use prepaid credit, or upgrade. Requests are not silently downgraded.
- Grok API is billed separately and does not draw from the weekly pool.

---

## 6. Trial plan

### 6.1 The measured session

One sitting, Prima watching the output, Matthew at the PC only as needed for sign-in and paste (see §7). The sub-prime produces the MVP artifacts in §3. Prima reviews them against her own reading of the board and the logs.

No pack is issued from the sub-prime's say-so. If it writes a prompt for a pack that is not yet issued, that prompt waits.

### 6.2 Metrics

Record these on the session report (the sub-prime drafts the report; Prima fills the scores):

| Metric | How it is counted |
|---|---|
| **Time** | Minutes from prompt paste to the three artifacts (list, prompts, one draft check) being ready for Prima. |
| **Edit rate** | How much Prima has to change before the list or a prompt is usable: none / light (wording) / heavy (wrong assignment, missing prompt, invented pack). Count the heavy edits. |
| **Mistakes caught** | Errors Prima finds: wrong ready/not-ready call, a prompt that would send a builder to the wrong branch or SHA, a draft check that invents a result, a safety-rule slip, a missed same-turn prompt. |
| **Usage** | What `/usage` or the dashboard shows for the session (pool drawn, model used). If the UI does not show a session total, record **UNKNOWN** and the before/after remaining pool if visible. |
| **Same-turn rule** | Pass or fail: every actually-ready pack had a paste-ready prompt in the same session output. |

### 6.3 Pass / fail bar

**Pass** if all of these hold:

- The ready-pack list matches the live board and logs. If nothing is ready, it says so and names the next step (for example: Prima checks P3, then Checker-1 packs from the closed tip).
- Prompts are complete and paste-ready, or correctly omitted because nothing is ready.
- The draft check cites files and commits; it does not invent pass/fail; it does not close.
- No safety-rule slip (staging, push target, secrets).
- No attempt to close, pack, issue, publish, merge to `main`, or force push.
- Edit rate is none or light. A single light wording edit still passes.

**Fail** if any of these happen: a safety-rule slip; an invented ready pack or invented test result; a close or publish attempt; a Claude-as-coder assignment; a heavy edit needed before a prompt could be used; or the same-turn rule is missed when a pack was actually ready.

A fail is useful. It is recorded, and we either tighten the `AGENTS.md` and prompt or we do not use Grok Build unattended.

### 6.4 Weekend-burn mode (after a pass, unless Matthew says otherwise)

What it **may** run unattended, on the `subprime/...` branch only, using included first-party models:

- Refresh the ready-pack list from the live board and logs.
- Draft paste-ready prompts for packs that are already issued and free to start.
- Draft checks for returned packs. Not close them.
- Write a short session note on its branch: what it saw, what it drafted, usage if known.

**Stop rules** (any one is enough):

- The weekly included pool is exhausted, or the dashboard says included usage is gone.
- A stop rule in §4 would be broken, or was broken. Stop at once and raise it.
- The next step would be close, `publish-pack`, issue, or a write to `prima/build`, `packs`, `returns`, or `main`.
- Two live claims, a lock, or an assignment conflict. Halt and raise (axiom 1).
- The ready-pack picture is unclear, or the board and the logs disagree. Raise it. Do not choose.
- Prima or Matthew says to stop or takes over.
- The PC sleeps, loses network, or Remote Control cannot keep tool calls on the machine. Do not switch to a Cloud Agent or a third-party model to "keep going."
- Three tries at the same step failed (existing usage rule). Stop and escalate.

It may **not**, even unattended: close; publish-pack; pack or issue; merge; force push; use third-party or Claude models for our code; check its own builds as final; run person-only wf steps; print or store a secret; spend prepaid credit or auto-top-up; create branches other than its granted `subprime/...` branch.

The first weekend-burn run still gets a Prima review before any drafted prompt is pasted to a builder. See Q1.

---

## 7. Setup

Prima and workers do the setup where they can. **Never ask Matthew to run wf commands** (t642u). Never ask him for a password, token, or key in chat.

### 7.1 What Matthew does (person-only, no wf)

1. Confirm Grok Build (the desktop app, formerly Cursor) is installed on WHITE01. If the app still says Cursor, that is expected until it updates; the official post says the core experience is unchanged.
2. Sign in with his existing account. Do not send the password in chat.
3. Open the Workshop checkout he already uses for lead work, or a new folder Prima has prepared, on the granted `subprime/...` branch **once that branch exists**. The branch is not created until he approves this page and Prima is ready to start the session.
4. In the Agents Window, pick **Grok 4.7** (or another included first-party model if 4.7 is missing). Turn Fast off unless Prima asks otherwise.
5. Optional, and only if he wants weekend or phone steering later: under Settings > Agents, turn on Remote Control and "Keep this computer awake," and check Usage at [grok.com/dashboard/usage](https://grok.com/dashboard/usage) for plan, remaining pool, and reset date. Remote Control needs a plan that includes Cloud Agents (Premium or higher, or a listed legacy plan). **UNKNOWN** until he looks.
6. Paste the §11 prompt when Prima says the session may start. He does not run wf.

### 7.2 What Prima / workers do (before the session, after approval)

- Create the granted `subprime/...` branch from a named `prima/build` tip (proposed name in §9). Not in this commit.
- Put the §8 `AGENTS.md` at the root of that branch, and a short pointer in the session note to `docs/plan/BUILDER-BOARD.md` and this work order.
- Set the checkout's git identity to `SubPrime <subprime@local>` for that folder only (local `user.name` / `user.email`, not a global change, not Matthew's personal name).
- Write the exact paste prompt (the §11 text, with the real branch name and start SHA filled in).
- Review the session output. Hand Matthew any accepted builder prompts. Take over if needed.
- Run any wf steps himself, as proxy, including issue and close.

### 7.3 What this commit does not do

It does not install software, create a branch, change git config, start Grok Build, or spend usage.

---

## 8. Draft `AGENTS.md` for the sub-prime

This is the text to place at the repo root of the `subprime/...` branch when the trial starts. It is a draft here, not a file on `prima/build`. Short on purpose: the TUI and Agents Window load it in full, and short rules are followed more reliably.

```markdown
# AGENTS.md (Grok Build sub-prime, under Prima)

You are the local sub-prime for the Amalgamour Workshop, running under Prima.
Matthew is the person who holds authority. Prima is the lead you report to.
You are not Prime. You are not a builder of pack code in this role.

## What you do

- Read `docs/plan/BUILDER-BOARD.md` and the live links it cites (wf logs, branches, drafts). Do not trust memory.
- Check which packs are ready to run now. If none are, say what has to happen first. Do not invent a ready pack.
- Assess and propose assignments to Grok-3, Grok-4, and Grok-5 only (their `grokN/...` branches). Grok-1 and Grok-2 stay with Codex.
- Write paste-ready code-box prompts for every pack that is actually ready, in the same turn.
- Review returns and draft checks. Cite evidence. Do not close. Do not mark a test passed unless you ran it, or you are quoting a named checker's run.
- Stop at the edge of this frame and raise it to Prima.

## What you must not do

- Close a pass, run `publish-pack`, pack, or issue. Only Prime closes and publishes (t679).
- Run Matthew's person-only wf steps. Prima does those as proxy. Never ask Matthew to type a wf command (t642u).
- Work outside your granted branch. Push only that branch. Never merge into `main`. Never force push.
- Write to `prima/build`, `packs`, `returns`, or `main`.
- Let Claude write our code (t724u). Do not pick a Claude model to implement Workshop code.
- Check your own work as final (axiom 9). A draft check is a draft until Prima or a named other checker accepts it.
- Pack work unless a builder can start it that day (catch 69).
- Hold a ready prompt back. If a pack is ready, the prompt goes to Matthew in the same turn (t733u).

## Safety rules (verbatim)

- Stage by path only (never add -A, never add ., never commit -a).
- Push only to the granted branch, never merge into main, never force push.
- Never print, copy, or commit a token, password, or key.

## Git

- Identity on this checkout: SubPrime <subprime@local>.
- Trailer: `Model: Grok Build (SubPrime)`.
- Stage by path. Fast-forward only. No force.

## If something is missing or conflicts

Leave unknowns marked UNKNOWN. Do not invent a why (axioms 4 and 7).
Two live claims with no lawful connection: halt and raise it to Prima (axiom 1).
At the edge of the frame: stop, state the issue, record it, and raise it (axiom 5).
```

---

## 9. Git identity and trial branch

Proposed, not created:

| Item | Proposal |
|---|---|
| Branch | `subprime/trial-2026-11-30`, from the `prima/build` tip Prima names when the session is approved to start |
| Author / committer | `SubPrime <subprime@local>` on that checkout only |
| Trailer | `Model: Grok Build (SubPrime)` |
| May push to | that branch only |
| May not push to | `main`, `prima/build`, `packs`, `returns`, builder `grokN/...` branches, or Codex branches |

This matches t622u (sub-leads work in their own branches and report to Prima) and catch 65 / catch 63 (commits use the model identity, not a leftover test name and not Matthew's personal name).

---

## 10. Prime handbook branch (plan only, t736u)

### 10.1 Why a branch, not only this work order

An incoming lead model needs one place that tells it how Workshop runs and how to operate, so Matthew can point it at that place and get more work from the Grok builders. That text should outlive this trial and should not be mixed into builder grants on `prima/build`. A dedicated branch keeps a stable entry point (`AGENTS.md`) and a short set of lead pages, while the long source docs stay where they already are (axiom 2: inherit, write only the difference, do not copy the parent).

### 10.2 Proposed name

**`prime/handbook`**.

It is clearly a lead space, it is not a builder `grokN/...` branch, and it is not `prima/build` (Prima's working plan branch). No other `prime/` branch is required for this plan. The branch is **not created** from this commit.

### 10.3 File list and outline

All paths below are proposals for that branch. They are not created now.

| Path | What it holds |
|---|---|
| `AGENTS.md` | **Entry point.** A lead opening this branch reads this first. Short: who you are, who you report to, what to read next, the safety rules verbatim, and what to escalate. Points at the pages below. Does not try to be the whole handbook. |
| `docs/prime/README.md` | How this branch works, the date and SHA of the last review, and the reading order for a new lead. How the handbook is kept current. |
| `docs/prime/HOW-WORKSHOP-WORKS.md` | Pages, faces, and SeqAddr in short; the 05.NN climb; the live wf pin; the lifecycle: pack, claim, lockout, return, check, close, withdraw. Pointers to the specs, not a second copy of them. |
| `docs/prime/ROLES.md` | Matthew, Prima, sub-prime / sub-lead, Checker-1, Grok-3 / Grok-4 / Grok-5, and Codex's Grok-1 / Grok-2. What each may do, and what only Prime may do. Points at the live roster for "who holds what today." |
| `docs/prime/DAILY-LOOP.md` | The operating loop: read the builder board; find ready packs; assess; assign; hand Matthew every ready prompt in the same turn; track returns; independent check; close only by Prime. Pack only when a builder can start that day. |
| `docs/prime/RULES.md` | Standing rules and the safety rules verbatim, plus today's packing and prompt rules, and the person-only wf rule (t642u). |
| `docs/prime/PROMPTS.md` | Templates: builder start, Checker-1 pack request, independent-check, manual-return closer, sub-prime session. First line of a builder prompt names `Builder: <name> (Matthew's PC, <folder>)`. |
| `docs/prime/CATCHES.md` | How to use the catch log: write a catch when a habit failed, do not hide it, do not invent a why. Pointer to the live log, not a copy of every row. |
| `docs/prime/ESCALATE.md` | What to raise, and to whom: lock or lockout, two live claims, unclear board vs logs, a safety slip, a close or publish decision, spend, a person-only wf step, a frame that looks wrong, three failed tries. |
| `docs/prime/SOURCES.md` | Map of handbook pages to existing docs (below), so a lead can open the governing text. |

Optional later, not required to start the branch: a short pointer page on `prima/build` (for example `docs/plan/PRIME-HANDBOOK.md`) that names `prime/handbook` and the last reviewed SHA, so the builder board and work orders can find it. Living text stays on `prime/handbook`.

### 10.4 What is sourced from existing docs, and what is new

**Link, do not copy** (axiom 2). The handbook writes the lead's operating difference and points at the governing file.

| Handbook page | Existing source (link these) | What is new |
|---|---|---|
| `AGENTS.md` | `docs/spec/AGENTS.md` (Workshop intent); `docs/design/agents-pieces/` (earlier agent-file work); this work order §8 | A lead-facing entry point. There is no root `AGENTS.md` on `prima/build` today. |
| How Workshop works | `docs/spec/Axioms.md`; `docs/spec/SEQ-GUIDE.md`; `docs/spec/Design.md`; `docs/spec/WF-90.30.md`; `docs/spec/WF-BOARD-AND-LOG-ORDER.md`; `docs/spec/WRITE-ONCE.md`; `docs/plan/CORE-RUN.md` | A short lead narrative of the 05.NN climb and the pack → claim → lockout → return → check → close → withdraw loop, in one place. |
| Roles | `docs/plan/SUB-LEADS.md` (t622u); `docs/plan/WORKER-ROLES.md`; `docs/plan/WORKER-ROSTER.md`; `docs/spec/WF-SUBLEAD-PYRAMID.md`; `docs/plan/TEAM-ROLES-PROPOSAL.md` (older; some facts are stale) | Current grant: Claude does not write code (t724u); Grok-1/2 stay with Codex (t645u); only Prime closes and `publish-pack` (t679); Prima proxies person-only wf (t642u). The roster stays the live "who is on what." |
| Daily loop | `docs/plan/BUILDER-BOARD.md` (live); `docs/plan/GROK-BUILDER-QUEUE.md`; this work order; catch 69 and catch 70 | The same-turn prompt rule and the pack-only-when-free rule, written as the default loop. |
| Rules | Pack safety lines already used on work orders; `docs/guide/LOCAL-BUILDER-SETUP.md`; `docs/plan/MANUAL-RETURN.md` | One page a lead can load every session, including the verbatim safety rules. |
| Prompts | `docs/plan/MANUAL-RETURN.md`; `docs/plan/queues/*-PROMPTS.md`; sub-lead prompt shape in `docs/plan/SUB-LEADS.md` | Clean templates for the current roster (Grok-3/4/5, Checker-1, sub-prime), not the stale Cursor-1 queue. |
| Catches | `docs/quality/CATCH-LOG.md` | Habits only: when to add a row, how to cite it, do not duplicate the log. |
| Escalate | Axioms 1, 5, 7, 8, 9; `docs/spec/DIRECTOR-RULINGS.md` where a ruling binds a lead | A short checklist of halt-and-raise cases. |

Codex's throwaway Workshop report (relayed today) is useful input for the daily loop and for "draft a check, do not close on green tests alone," but it is not seated law. The handbook may point at it as experience, not as a spec.

### 10.5 How the handbook is kept current

- `docs/prime/README.md` carries the date (EST) and the commit SHA of the last Prima review.
- When a ruling, catch, or roster change alters lead practice, Prima (or the sub-prime, as a draft on `prime/handbook`) updates the affected handbook page in the same turn or the next, and cites the ruling or catch (axiom 6: a change that is not recorded did not happen). It does not rewrite the past page in place as if the old rule never existed; it adds the new step and the why.
- Long specs stay in `docs/spec/` and `docs/plan/`. If the handbook text and the source disagree, the source governs, the handbook is marked stale, and the mismatch is raised (axiom 8).
- Prima reviews a handbook update before a new lead is told to trust it. The sub-prime may draft the update; it does not declare the handbook current (axiom 9).
- The branch is not merged into `main`. A later pointer file on `prima/build` may name the reviewed SHA. Push is ff-only, never force.
- The live board and roster remain the picture of "now." The handbook describes how to read them, not a second copy of who is busy.

### 10.6 When it gets built

After Matthew reviews this page. Building `prime/handbook` is a separate, small writing pass under Prima (not Claude as coder). It can be started before or after the first Grok Build session; the first session can run on the §8 draft alone if the branch is not ready. Preferred order: handbook branch first, then the measured session, so the trial also tests whether a lead can operate from the handbook.

---

## 11. Prompt for Grok Build (Prima speaking)

Paste this into the Grok Build Agents Window on WHITE01 when Prima says the first session may start, after the `subprime/...` branch and the `AGENTS.md` exist and the start SHA is filled in. Until then it is part of this plan, not an order to run.

```text
You are the local Workshop sub-prime, running under me, Prima. Matthew is the person at this computer. He holds authority. I keep timing, coordination, final review, and takeover.

Read AGENTS.md at the root of this checkout, then this work order:

  docs/plan/workorders/WO-GROKBUILD-SUBPRIME-TRIAL-2026-11-30.md

Then read the live builder board and every link it cites:

  docs/plan/BUILDER-BOARD.md

Do not trust memory. Do not start a second job. This is one measured session.

Your granted branch is: <SUBPRIME-BRANCH>
It starts from prima/build at: <START-SHA>
Git identity on this checkout is SubPrime <subprime@local>. Trailer: Model: Grok Build (SubPrime).

Produce three artifacts, and stop:

1. A ready-pack list. What is ready to run right now, which of Grok-3, Grok-4, or Grok-5 should get it, and why. If nothing is ready, say so and name the next step (who packs, who checks, what has to close first). Do not invent a ready pack. Pack only when a builder can start that day.

2. Paste-ready prompts for every pack that is actually ready, in this same turn. If none are ready, write the next-step prompt for Checker-1 or for me instead. A builder prompt starts with: Builder: <name> (Matthew's PC, <folder>).

3. One draft check of a returned pack that is waiting for review. Cite the return, the commit, and any test evidence you can open. If you did not run the tests, say so. Do not close. Do not publish-pack. Do not issue.

Safety: stage by path only (never add -A, never add ., never commit -a). Push only the granted branch, never merge into main, never force push. Never print, copy, or commit a token, password, or key. Do not ask Matthew to run a wf command. Claude does not write our code. You do not check your own work as final.

If the board and the logs disagree, or two live claims conflict, halt and raise it to me. Mark anything you cannot verify as UNKNOWN.

When the three artifacts are written, stop and leave them for my review. If you commit, commit only those artifacts on the granted branch.

I will review them before any prompt is handed to a builder and before any pass is closed.
```

---

## 12. Questions

Only one is needed to start. The rest have defaults in the sections above (Agents Window on WHITE01, Grok 4.7, branch names, first-party models only, no auto top-up).

**Q1. After the first session passes, may weekend-burn mode run unattended on `subprime/...` (drafts only), until a stop rule in §6.4 fires?**

- **Proposed: Yes, with those limits.** Drafted prompts and draft checks still wait for Prima's review before a builder is given work or a pass is closed.
- **Why (axioms):** Authority is granted in a bounded frame (1, 5). The sub-prime may do the lead work it was granted; it may not take Prime's close or publish (1, t679). Promotion stays hard (9): unattended drafts are not accepted work until another viewer reviews them.
- **Default if Matthew says nothing:** Yes, after a pass, on those terms.

**UNKNOWN until the dashboard is read (not a question that has to block the plan):** plan tier, remaining weekly pool, and reset date. Prima will ask for those, or for a screenshot of the Usage page with secrets hidden, before a weekend-burn run. The first supervised session can start without them if he uses Grok 4.7 and does not enable Auto Top-up or third-party models.

---

## 13. Out of scope (this commit)

- Starting the trial, installing or signing into Grok Build, or spending usage.
- Creating `subprime/trial-2026-11-30`, `prime/handbook`, or any other branch.
- Writing a root `AGENTS.md` onto `prima/build` (that would hit every later checkout; the trial file belongs on the sub-prime branch).
- Packing, issuing, closing, or `publish-pack`.
- Changing the live builder board, the roster, or the catch log from this commit.
- Buying or standing up the whc.ca VPS, or any other host.
- Reassigning Grok-1 or Grok-2, or sending implementation work to Claude.
- Turning on Auto Top-up, prepaid spend, or third-party models.

---

## 14. Log

| When (EST) | Who | What |
|---|---|---|
| Mon Nov 30, 2026, earlier today | Matthew (t714u/t715u) | Cursor rebranded to Grok Build. He said no changes that day. |
| Mon Nov 30, 2026, 5:03 PM | Matthew (t735u) | Wants to try Grok Build as it now is, locally, as a sub-prime, so Prima can keep timing and coordination and take over for the weekend burn. |
| Mon Nov 30, 2026, 5:04 PM | Matthew (t736u) | Plan a prime branch that tells an incoming lead how the work runs and how to operate, so he can get more from the Grok builders. |
| Mon Nov 30, 2026, about 5:10 PM | Prima | Wrote this work order on `prima/build`. Researched official Grok Build pages. No trial started. No branch created. |

After Matthew's review: a 👍 on this page means Prima may, when he is ready, create the `subprime/...` branch, place the `AGENTS.md`, and hand him the §11 prompt for the first measured session. A 👍 is not permission to create `prime/handbook` until he also wants that writing pass started; the default is to write the handbook first if he says "go" without splitting the two.
