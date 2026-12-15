# redraft 0.1.0

Rust CLI for the **redraft cycle**: copy draft N to N+1, attach inline review notes, integrate changes, and run a **passage-level check** so nothing good is lost without a struck note.

Design authority: `docs/design/cores/redraft/Redraft Core Design.html` @ 954bd07d.

## Download (release)

From GitHub Releases, tag **`redraft-0.1.0`**:

| Asset | Platform |
| --- | --- |
| `redraft.exe` | Windows 10+ (PowerShell) |
| `redraft` | Linux x86_64 |

Or build from source:

```bash
cargo build --release -p redraft
# binary: target/release/redraft  (or target-builder/release/redraft)
```

## PowerShell walkthrough (sample)

Use the small sample in `bench/redraft/sample/`:

```powershell
cd bench\redraft\sample
..\..\..\target\release\redraft.exe init --name sample-demo
..\..\..\target\release\redraft.exe start --from 01 --to 02
..\..\..\target\release\redraft.exe note --id R001 --passage p001 --kind change --words "Say hello to the Director."
# Edit draft-02.md passage p001 (change the prose to match the note), then:
..\..\..\target\release\redraft.exe strike R001 --by director
..\..\..\target\release\redraft.exe check --base 01 --draft 02
..\..\..\target\release\redraft.exe status
```

### Sample output (check PASS)

```
redraft-check: base=draft-01.md draft=draft-02.md
redraft-check: RESULT PASS (0 findings)
SUMMARY: lost=0 open=0 unasked=0 orphan_strike=0
redraft: project: sample-demo
redraft: drafts: 01 02 | open_notes: 0 | last_check: PASS (0 findings)
```

### Sample output (check FAIL — open note)

```
redraft-check: RESULT FAIL (1 findings)
FINDING OPEN R002 p002 change
  "Change something."

SUMMARY: lost=0 open=1 unasked=0 orphan_strike=0
```

## Commands (as built)

| Command | Purpose |
| --- | --- |
| `redraft init --name NAME` | Create `.redraft/project.toml` (setup helper — see assumptions) |
| `redraft seed --draft 01 --from FILE` | Write `draft-01.md` with paragraph passage markers (bootstrap helper) |
| `redraft start --from 01 --to 02` | Byte copy + hash verify |
| `redraft note --id R005 --passage p012 --kind change --words "…"` | OPEN inline note |
| `redraft list --open` | List OPEN notes |
| `redraft strike R005 --by director` | STRUCK timestamp + integrator |
| `redraft reread --draft 02` | Log reread pass |
| `redraft check --base 01 --draft 02` | Passage audit → PASS/FAIL |
| `redraft status` | Drafts, open notes, last check |

Clay benchmark transcript (real run): `bench/redraft/tool-demo-transcript.txt`.

Model: Cursor (builder)