# HAND-STEPS — every step done by hand

**Hard rule (Matthew, t686u):** "It must also state where compute wasn't possible and it did it by hand. So we can see gaps and it not just break."

Every step done by hand, because the compute (wf, scripts, checks) could not do it, gets one row here.
No exceptions. A hand step with no row is a mistake and gets a catch-log row.
The same step is also tagged in the wf log, so the two point at each other (axiom 8).

Codex tags each row through `wf face-write 90.50.10.1701 06` with `HAND Hnn` and the row link. Prima can use the same tag in its check or signoff note. The row links back to the resulting line in `log.jsonl`. Add a face 06 tag before drafting or after packing so the draft keeps its pinned note. Pre-page tags follow initialization. See [design §7](DESIGN.md#7-hand-steps-and-tags).

Why: a hand step shows a gap in the compute. We want to see the gaps, not just the breaks (axioms 3C and 7).

| Id | When (EST) | Page and pass | What was done by hand | Why the compute could not do it | Who did it | wf log tag (entry) | Link |
|---|---|---|---|---|---|---|---|
| <a id="h00"></a>H00 | Sun Nov 29, 2026, about 9:00 PM | none (seed) | Prima made this branch and copied the handed-in files by a shell script, not by wf. | wf has no command to seed a new space or copy design files in. | Prima | [Entry 2](pages/90.50.10.1701/log.jsonl#L2) | [Manifest](../HANDED-IN.md) |
| <a id="h01"></a>H01 | Mon Nov 30, 2026, 11:21 AM | 1701 setup | Created the isolated lead worktree and branch from the seed. | wf does not provision a worktree on a granted throwaway ref. | Codex | [Entry 3](pages/90.50.10.1701/log.jsonl#L3) | [Branch layout](DESIGN.md#3-where-it-lives-and-how-it-travels) |
| <a id="h02"></a>H02 | Mon Nov 30, 2026, 11:21 AM | 1701 setup | Wrote the work template and two draft briefs. | a823 fills the fixed pack templates from job data. It cannot author the job fields or the two assignments. | Codex | [Entry 4](pages/90.50.10.1701/log.jsonl#L4) | [Template](templates/1701-work.md), [Grok-1 draft](packs/GROK-1.md), [Grok-2 draft](packs/GROK-2.md) |
| <a id="h03"></a>H03 | Mon Nov 30, 2026, 11:21 AM | 1701 setup | Relayed the approved branch grant to Prima for the initializer. | wf cannot turn an approved brief into a person-only init entry or deliver the request to the proxy. | Codex | [Entry 5](pages/90.50.10.1701/log.jsonl#L5) | [Grant in the brief](https://github.com/Amalgamour/Workshop/blob/5a20af6/docs/plan/WORKSHOP-MODEL-PONG-BRIEF.md#L178-L199) |
| <a id="h04"></a>H04 | Mon Nov 30, 2026, 11:21 AM | 1701 setup | Published the design and draft briefs on the lead branch using explicit Git paths. | a823 `publish-pack` targets the shared `packs` branch and has no throwaway publish option. | Codex | [Entry 6](pages/90.50.10.1701/log.jsonl#L6) | [Design and pack index](README.md) |
| <a id="h05"></a>H05 | Mon Nov 30, 2026, 11:21 AM | 1701 setup | Used Git to inspect the worktree before any page existed. | The pinned `wf board` does not accept the model's required flags. | Codex | [Entry 7](pages/90.50.10.1701/log.jsonl#L7) | [Board flag evidence](#board-flag-evidence) |
| <a id="h06"></a>H06 | Mon Nov 30, 2026, 11:26 AM | 1701 init (entry 1) | Prima ran `wf init-page 90.50.10.1701` as Matthew's proxy (t641u, under construction), on the box, on top of Codex's `1de8794`, with Codex's exact command (t689u). Matthew chose this at 11:26 AM EST. Note: a823 `init-page` ignores `--branch`; it is not recorded. | Codex's checkout is on Matthew's PC, which Prima cannot reach. The compute cannot yet ask Matthew for approval itself, so a person-only step runs by proxy. | Prima, for Matthew | [Entry 8](pages/90.50.10.1701/log.jsonl#L8) tags [init entry 1](pages/90.50.10.1701/log.jsonl#L1) | [Page log](pages/90.50.10.1701/log.jsonl) |
| <a id="h07"></a>H07 | Mon Nov 30, 2026, 11:32 AM | 1701 setup | Fast-forwarded the lead worktree on Matthew's PC to the seed from Prima's box. | The model uses Git to transfer the generated page across hosts. This branch flow excludes `wf intake`. | Codex | [Entry 9](pages/90.50.10.1701/log.jsonl#L9) | [Seed commit](https://github.com/Amalgamour/Workshop/commit/71c5c46e2610242e01746c65dab58365a389d339) |
| <a id="h08"></a>H08 | Mon Nov 30, 2026, 11:32 AM | 1701.05.01 | Published the sealed pack and page views by exact Git paths. | The stock publish command targets the shared `packs` branch. | Codex | [Entry 10](pages/90.50.10.1701/log.jsonl#L10) | [Sealed pack](pages/90.50.10.1701/05.01/PACK.md) |
| <a id="h09"></a>H09 | Mon Nov 30, 2026, 11:32 AM | 1701.05.01 | Wrote the model-specific setup and how Prima hands its check back from the box. | The stock setup prints shared-branch examples, and a823 has no way to transfer the generated check on this scoped branch. | Codex | [Entry 11](pages/90.50.10.1701/log.jsonl#L11) | [Handoff design](DESIGN.md#3-where-it-lives-and-how-it-travels) |
| <a id="h10"></a>H10 | Mon Nov 30, 2026, 11:51 AM | 1701.05.01 | Pulled Prima's approval and updated the operating instructions for Matthew's t691u handoff. | wf does not read review notes or amend the model's run instructions. | Codex | [Entry 19](pages/90.50.10.1701/log.jsonl#L19) | [Prima's review](reports/PRIMA-REVIEW-1.md) |
| <a id="h11"></a>H11 | Mon Nov 30, 2026, 11:51 AM | 1701.05.01 | Created a separate Grok-1 checkout at the exact sealed start with Git. | The pack pins a SHA, and a823 does not provision this worktree. | Codex | [Entry 20](pages/90.50.10.1701/log.jsonl#L20) | [Sealed pack](pages/90.50.10.1701/05.01/PACK.md) |
| <a id="h12"></a>H12 | Mon Nov 30, 2026, 11:51 AM | 1701.05.01 | Ran the local Grok dispatcher with the exact claim command allowed. The installed Windows runner reported that its sandbox profile could not be enforced. | wf issues the pack and records the claim, but does not launch a worker or set its permissions. | Codex | [Entry 21](pages/90.50.10.1701/log.jsonl#L21) | [Grok-1 claim](pages/90.50.10.1701/log.jsonl#L18) |
| <a id="h13"></a>H13 | Mon Nov 30, 2026, 11:51 AM | 1701.05.01 | Published the claim and updated run instructions by explicit Git paths. | a823 has no publish command for this branch. | Codex | [Entry 22](pages/90.50.10.1701/log.jsonl#L22) | [Pass view](pages/90.50.10.1701/05.md) |
| <a id="h14"></a>H14 | Mon Nov 30, 2026, before 11:58 AM | 1701.05.01 | Matthew relayed Claude’s read-only review. Codex used it to pin the seal, diff, and branch-tip checks. | The throwaway page has no route for importing advisory reviews. | Matthew and Codex | [Entry 23](pages/90.50.10.1701/log.jsonl#L23) | [Review findings](reports/1701-05.01-STOP.md#claudes-review) |
| <a id="h15"></a>H15 | Mon Nov 30, 2026, before 11:58 AM | 1701.05.01 | Copied 33 starter files byte-for-byte into Grok-1’s isolated worker checkout. | The headless worker’s copy command was denied. | Codex | [Entry 24](pages/90.50.10.1701/log.jsonl#L24) | [Runner evidence](reports/1701-05.01-STOP.md#runner-evidence) |
| <a id="h16"></a>H16 | Mon Nov 30, 2026, before 11:58 AM | 1701.05.01 | Restored `cmd.rs` from the starter and removed an uncommitted probe note. | The runner had written placeholders while probing permissions and could not read back the starter. | Codex | [Entry 25](pages/90.50.10.1701/log.jsonl#L25) | [Runner evidence](reports/1701-05.01-STOP.md#runner-evidence) |
| <a id="h17"></a>H17 | Mon Nov 30, 2026, about 11:58 AM | 1701.05.01 | Stopped at the rejected external source handoff and requested explicit authority for the named files. | Automatic approval rejected sending private source to Grok Build without specific authorization. | Codex | [Entry 26](pages/90.50.10.1701/log.jsonl#L26) | [Stop report](reports/1701-05.01-STOP.md) |
| <a id="h18"></a>H18 | Mon Nov 30, 2026, about 11:58 AM | 1701.05.01 | Published the stop report and page notes by explicit Git paths. | The a823 publish command targets the shared packs branch. | Codex | [Entry 27](pages/90.50.10.1701/log.jsonl#L27) | [Pass view](pages/90.50.10.1701/05.md) |

## Board flag evidence

`wf.exe board --as Codex --branch throwaway/model-pong/lead` exited 1 on Windows using a823ee284574be3d9f6247925b9088137a27a539.

```text
wf: refused: wf board takes only --all, --card NN and --stall-hours H, not --as
```

The model's public view is the generated `05.md` and its page log. The file view and explicit branch links cover this display step.
