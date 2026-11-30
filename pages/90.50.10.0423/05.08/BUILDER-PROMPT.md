=== BUILDER PROMPT 90.50.10.0423.05.08 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `grok4/0423-close-who-2026-11-30` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b grok4/0423-close-who-2026-11-30 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0423/05.08/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0423 08
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0423.05.08 bc8308b8b398e001b561abf1fc4179d0ca8923a0
4. Do the work inside work\ . Touch only: src/cmd.rs, src/lib.rs, tests/page_close_who.rs, .workshop/returns/90.50.10.0423.05.08.md
   Run the checks: git grep -q -F -e "fn non_prime_close_is_refused" -- tests/page_close_who.rs
5. Copy pages/90.50.10.0423/05.08/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0423.05.08.md and fill every line.
   The "pack:" line is this pack's hash: f184f623521ac3cb54c51c55a15ab34af397e11003a15ea0f976602d5361c350
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0423.05.08.md <each file you changed>
     git -C work commit -m "90.50.10.0423.05.08: <what you did>"
7. Return and push (wf merges your commit into grok4/0423-close-who-2026-11-30, records the return, and pushes):
     wf.exe return 90.50.10.0423 08 --branch grok4/0423-close-who-2026-11-30 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0423.05.08.md --push
8. Tell Matthew: "returned 90.50.10.0423.05.08" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
