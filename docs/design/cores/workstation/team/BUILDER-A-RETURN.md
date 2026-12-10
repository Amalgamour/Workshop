# Builder A return

Session: `bc-2b6a68a2`  
Branch pushed: `cursor/workstation-build-a-2026-12-10`  
Base: `3dc4868cd4e9000fd77a874fd863e85378da6194`

## Three demo fixes

1. **Resume compact context** — `print_resume_frame()` after sign-in when a stopped or partial session exists.
2. **Stop as command** — `command_gate()` before each job’s why prompt; `stop` runs the same path as other commands.
3. **Hand-back block** — `hand_back_field_names()` reads `RETURN-TEMPLATE.md` and lists field names on first screen and on resume.

## Commands run

```bash
cd demo/workstation/sample-worker
rm -rf .ws/sessions .ws/outbox
printf '%s\n' yes '' 'learn the demo' done 'wrote line one' stop | python3 ../ws.py
printf '%s\n' yes '' 'finish line two' done 'wrote line two' | python3 ../ws.py
```

Transcript updated: `docs/design/cores/workstation/DEMO-TRANSCRIPT.txt`  
Notes updated: `docs/design/cores/workstation/DEMO-NOTES.md`

## Prima answers applied

- **C-WS1:** WS-O2 unchanged; no Stage 2 / 0427 edits.
- **C-WS2:** Sign-in confirm every run left as OPINION NEEDED in DEMO-NOTES; no ask to Matthew.

## Tip SHA

Set by sub-prime after merge to `cursor/workstation-team-2026-12-10`.

Model: Cursor (builder)