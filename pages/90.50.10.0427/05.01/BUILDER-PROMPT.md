=== BUILDER PROMPT 90.50.10.0427.05.01 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `grok3/0427-local-clock-2026-12-08` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b grok3/0427-local-clock-2026-12-08 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch workflow --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0427/05.01/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0427 01
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0427.05.01 592da4e444e0b4943118d6e49e72757176772381
4. Do the work inside work\ . Touch only: crates/signin/, docs/spec/drafts/punch-clock/, Cargo.lock
   Run the checks: cargo test --locked -p workshop-signin; cargo build --locked -p workshop-signin
5. Copy pages/90.50.10.0427/05.01/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0427.05.01.md and fill every line.
   The "pack:" line is this pack's hash: e818e67f3a9e93e1b6f65f6e79dd2fe97786fb4e705aed2c4d527ab49b243fbb
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0427.05.01.md <each file you changed>
     git -C work commit -m "90.50.10.0427.05.01: <what you did>"
7. Return and push (wf merges your commit into grok3/0427-local-clock-2026-12-08, records the return, and pushes):
     wf.exe return 90.50.10.0427 01 --branch grok3/0427-local-clock-2026-12-08 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0427.05.01.md --push
8. Tell Matthew: "returned 90.50.10.0427.05.01" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
