=== BUILDER PROMPT 90.50.10.0707.05.04 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `checker1/merge-pack-2026-11-30` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b checker1/merge-pack-2026-11-30 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0707/05.04/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0707 04
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0707.05.04 5a20af6aa7a02b438aa0577fe85b69ed124fc897
4. Do the work inside work\ . Touch only: docs/checks/
   Run the checks: git diff --quiet 5a20af6aa7a02b438aa0577fe85b69ed124fc897 HEAD -- docs/checks && exit 1 || exit 0; git diff --quiet 5a20af6aa7a02b438aa0577fe85b69ed124fc897 HEAD -- . ":(exclude)docs/checks" ":(exclude).workshop/returns"; git ls-files --error-unmatch .workshop/returns/90.50.10.0707.05.04.md; git grep -q -F -e "Time spent" -- .workshop/returns/90.50.10.0707.05.04.md
5. Copy pages/90.50.10.0707/05.04/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0707.05.04.md and fill every line.
   The "pack:" line is this pack's hash: 241e0c99226d20ad62c536b9100183a1d98711f491bc790be7ed1c01de284fe4
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0707.05.04.md <each file you changed>
     git -C work commit -m "90.50.10.0707.05.04: <what you did>"
7. Return and push (wf merges your commit into checker1/merge-pack-2026-11-30, records the return, and pushes):
     wf.exe return 90.50.10.0707 04 --branch checker1/merge-pack-2026-11-30 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0707.05.04.md --push
8. Tell Matthew: "returned 90.50.10.0707.05.04" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
