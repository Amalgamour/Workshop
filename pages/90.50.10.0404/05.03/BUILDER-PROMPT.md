=== BUILDER PROMPT 90.50.10.0404.05.03 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `pass/90.50.10.0404.05.03` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b pass/90.50.10.0404.05.03 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0404/05.03/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0404 03
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0404.05.03 b382c7c5debf274502d1d1f9371815f37915eb96
4. Do the work inside work\ . Touch only: src/why_first.rs, src/cmd.rs, src/render.rs, templates/pack.txt, templates/return.txt, templates/prompt.txt, templates/agents.txt, templates/v5/return.txt, templates/v5/agents.txt, templates/v5/prompt.txt, tests/page_why_first.rs
   Run the checks: cargo test --lib; cargo test --test page_why_first; cargo test --test page_0408
5. Copy pages/90.50.10.0404/05.03/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0404.05.03.md and fill every line.
   The "pack:" line is this pack's hash: 5b1c9221a1fdffff067ae0d9a86204d120d0c334113fc1d0b2ba984dab75dec0
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0404.05.03.md <each file you changed>
     git -C work commit -m "90.50.10.0404.05.03: <what you did>"
7. Return and push (wf merges your commit into pass/90.50.10.0404.05.03, records the return, and pushes):
     wf.exe return 90.50.10.0404 03 --branch pass/90.50.10.0404.05.03 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0404.05.03.md --push
8. Tell Matthew: "returned 90.50.10.0404.05.03" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
