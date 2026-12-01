=== BUILDER PROMPT 90.50.10.1703.05.04 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `throwaway/model-pong/grok1` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b throwaway/model-pong/grok1 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.1703/05.04/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.1703 04
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.1703.05.04 1b14cd96976d86a33ea9abdb3f2d29463cc25a89
4. Do the work inside work\ . Touch only: space/reports/classic-animation/index.html,space/reports/classic-animation/animation.test.cjs
   Run the checks: node --test space/reports/classic-animation/animation.test.cjs
5. Copy pages/90.50.10.1703/05.04/RETURN-TEMPLATE.md to work\space/.workshop/returns/90.50.10.1703.05.04.md and fill every line.
   The "pack:" line is this pack's hash: 0de5112d8541e87305460bb076f971a1cb79b50bce2cec9a282553e51c7be59d
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- space/.workshop/returns/90.50.10.1703.05.04.md <each file you changed>
     git -C work commit -m "90.50.10.1703.05.04: <what you did>"
7. Return and push (wf merges your commit into throwaway/model-pong/grok1, records the return, and pushes):
     wf.exe return 90.50.10.1703 04 --branch throwaway/model-pong/grok1 --commit (git -C work rev-parse HEAD) --file space/.workshop/returns/90.50.10.1703.05.04.md --push
8. Tell Matthew: "returned 90.50.10.1703.05.04" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
