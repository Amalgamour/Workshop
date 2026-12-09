=== BUILDER PROMPT 90.50.10.0498.05.11 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `pass/90.50.10.0498.05.11` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b pass/90.50.10.0498.05.11 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0498/05.11/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0498 11
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0498.05.11 f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
4. Do the work inside work\ . Touch only: docs/plan/s1-framing-11/
   Run the checks: test -f docs/plan/s1-framing-11/MVP-EVIDENCE-05.11.md; git grep -lF 'first claim wins' -- docs/plan/s1-framing-11/MVP-EVIDENCE-05.11.md | grep -q .; git grep -lF 'CURSOR-S1-FRAMING-11' -- docs/plan/s1-framing-11/MVP-EVIDENCE-05.11.md | grep -q .
5. Copy pages/90.50.10.0498/05.11/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0498.05.11.md and fill every line.
   The "pack:" line is this pack's hash: 6417a779ebd579702c9eccb0196ac194c2acc8afa5ca9a0fe23d2348b99834b4
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0498.05.11.md <each file you changed>
     git -C work commit -m "90.50.10.0498.05.11: <what you did>"
7. Return and push (wf merges your commit into pass/90.50.10.0498.05.11, records the return, and pushes):
     wf.exe return 90.50.10.0498 11 --branch pass/90.50.10.0498.05.11 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0498.05.11.md --push
8. Tell Matthew: "returned 90.50.10.0498.05.11" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
