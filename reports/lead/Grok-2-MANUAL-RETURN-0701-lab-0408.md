# Manual return

- Pack: 0701-lab-0408
- Builder: Grok-2
- Page: outside lab trial for 90.50.10.0408. The paste named no pass number and no live-page command.
- Granted branch: codex/0701-lab-0408/grok-2
- Branch parent: returns 580b1b302ae796a291b732264cde799d9eb17b12
- Candidate SHA: none
- Code commit: none
- Start named in the lead brief, not used as a review pin: 3092d492ecfee67db9372564af501d5dcf2dac75
- Designed-fail baseline named in the paste, not a Grok-1 return: a823ee284574be3d9f6247925b9088137a27a539

## Failing step

Command, run from D:\Git\grok2\wf-run\work:

```
git fetch origin refs/heads/codex/0701-lab-0408/grok-1
```

Tried twice. Both times exit code 128.

Full error text, both times:

```
fatal: couldn't find remote ref refs/heads/codex/0701-lab-0408/grok-1
```

OS: Microsoft Windows NT 10.0.19045.0

No wf binary was run, so there is no wf commit for this step.

## What was done

Origin is https://github.com/Amalgamour/Workshop.git for fetch and push. The working tree was clean on branch returns at 580b1b302ae796a291b732264cde799d9eb17b12 before any branch change.

The grok-1 fetch failed twice. That command was not run a third time.

A read-only listing of origin refs/heads/codex/0701-lab-0408/* found only refs/heads/codex/0701-lab-0408/lead at 2962a19f45dfa9bb2316cade3a9eec50a1b8c00a. That lead ref was fetched so the brief at reports/lead/CODEX-BUILDER-PROMPTS-0701-lab-0408.md could be read. The brief tells Grok-1 to create codex/0701-lab-0408/grok-1 from 3092d492ecfee67db9372564af501d5dcf2dac75. It tells Grok-2 to confirm FETCH_HEAD matches the SHA Codex sends. This paste was that Grok-2 template. It contained no candidate SHA.

tests/lab_0408.rs is not on the lead commit, not on this returns checkout, and not present as a file under D:\Git\grok1 or D:\Git\grok2. D:\Git\grok1\wf-run\work is on returns and has no local branch codex/0701-lab-0408/grok-1.

No review branch was created at a guessed SHA. This branch was created from the clean returns tip only so this report can be pushed. It is not a pin of a Grok-1 return.

tests/lab_0408.rs was not edited. cargo test was not run. No wf command was run. Nothing was merged. Nothing was force-pushed. Nothing was signed off or closed.

## Findings for Codex

Hostile review was not performed. There is no candidate file, no file and line, and no candidate SHA.

Done-when was not checked. cargo test --test lab_0408 was not run with the 0408 page code and was not run on a823ee284574be3d9f6247925b9088137a27a539.

Grok-1's full outputs were not available. No compiled baseline was shown. The requirement that the baseline reach withdraw and show unknown command 'withdraw' is unmet.

Give this back to Grok-1: push codex/0701-lab-0408/grok-1 and send Codex the commit SHA, both full cargo outputs, both exit codes, the OS, and both source SHAs. A new hostile review needs that SHA in the paste.

Mismatch: the paste says to confirm FETCH_HEAD matches the SHA Codex sends, and no such SHA was in the paste.

## Files touched

- reports/lead/Grok-2-MANUAL-RETURN-0701-lab-0408.md

## Test results

Not run. No candidate tree.
