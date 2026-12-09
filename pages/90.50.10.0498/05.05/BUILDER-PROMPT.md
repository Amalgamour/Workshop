=== BUILDER PROMPT 90.50.10.0498.05.05 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `pass/90.50.10.0498.05.05` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b pass/90.50.10.0498.05.05 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0498/05.05/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0498 05
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0498.05.05 f8ae386366dd5f06c3e5e0380594bd5c77d6dccb
4. Do the work inside work\ . Touch only: docs/plan/s1-framing-05/
   Run the checks: test -f docs/plan/s1-framing-05/artifacts/wf-session-transcript.txt; test $(grep -c '^=== \$ wf ' docs/plan/s1-framing-05/artifacts/wf-session-transcript.txt) -eq 16; test -f docs/plan/s1-framing-05/artifacts/git-grep-full.txt; git grep -nE '90.50.10.0498|stage1-framing|s1-framing-0' docs/plan/s1-framing-05/ | cmp -s - docs/plan/s1-framing-05/artifacts/git-grep-full.txt
5. Copy pages/90.50.10.0498/05.05/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0498.05.05.md and fill every line.
   The "pack:" line is this pack's hash: ada09faab4be108d36fa2c9bba928684101bc2204197e52e29f9aef1855f516b
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0498.05.05.md <each file you changed>
     git -C work commit -m "90.50.10.0498.05.05: <what you did>"
7. Return and push (wf merges your commit into pass/90.50.10.0498.05.05, records the return, and pushes):
     wf.exe return 90.50.10.0498 05 --branch pass/90.50.10.0498.05.05 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0498.05.05.md --push
8. Tell Matthew: "returned 90.50.10.0498.05.05" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
