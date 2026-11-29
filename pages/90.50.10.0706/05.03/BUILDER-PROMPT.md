=== BUILDER PROMPT 90.50.10.0706.05.03 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `claude-build/template-fields-2026-11-29` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b claude-build/template-fields-2026-11-29 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0706/05.03/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0706 03
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0706.05.03 67726e034451df11af67180d2a2a43ab59ffaa3d
4. Do the work inside work\ . Touch only: docs/spec/template-fields/
   Run the checks: git ls-files --error-unmatch docs/spec/template-fields/DESIGN.md; git ls-files --error-unmatch docs/spec/template-fields/SEQADDR-FIT.md; git ls-files --error-unmatch docs/spec/template-fields/FORK-CHECK.md; git ls-files --error-unmatch docs/spec/template-fields/HAND-OUT-HAND-BACK.md; git ls-files --error-unmatch docs/spec/template-fields/IDENTITY.md; git ls-files --error-unmatch docs/spec/template-fields/KINDS.md; git ls-files --error-unmatch docs/spec/template-fields/PRESENT.md; git ls-files --error-unmatch docs/spec/template-fields/MIGRATION.md; git ls-files --error-unmatch docs/spec/template-fields/WORKED-RETURN.md; git ls-files --error-unmatch docs/spec/template-fields/WORKED-PACK.md; git ls-files --error-unmatch docs/spec/template-fields/WORKED-GRANT.md; git ls-files --error-unmatch docs/spec/template-fields/WORKED-FACE00.md; git ls-files --error-unmatch docs/spec/template-fields/IMPLEMENTATION.md; git ls-files --error-unmatch docs/spec/template-fields/QUESTIONS.md
5. Copy pages/90.50.10.0706/05.03/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0706.05.03.md and fill every line.
   The "pack:" line is this pack's hash: 734af10b28d6387ab4e45559ec48caa0a5e6aecdd356850ab81e2e895055ee10
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0706.05.03.md <each file you changed>
     git -C work commit -m "90.50.10.0706.05.03: <what you did>"
7. Return and push (wf merges your commit into claude-build/template-fields-2026-11-29, records the return, and pushes):
     wf.exe return 90.50.10.0706 03 --branch claude-build/template-fields-2026-11-29 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0706.05.03.md --push
8. Tell Matthew: "returned 90.50.10.0706.05.03" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
