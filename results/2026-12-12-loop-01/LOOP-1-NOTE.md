# Workstation loop-1 (Builder A)

- **Branch (build/walk):** `workstation` @ `3a7c43e807a08f4b46afb7a040c6d67564618218`
- **Push branch:** `cursor/work-1`
- **Commands:**
  - `git fetch origin workstation && git checkout workstation`
  - `cargo build -q`
  - `cd demo/workstation/loop-worker && WORKSTATION_ROOT=. ../../../target/debug/workstation walk`
  - `python3 docs/design/template-grammar/check.py --pack demo/workstation/templates/loop-01/pack.tg.json --return demo/workstation/loop-worker/.ws/outbox/return.tg.json`
  - Same `check.py` for `demo/workstation/loop-face05/90.50.10.1701/05.01/return.tg.json`
- **Summary:** Grammar walk filed w01–w03; return in outbox and face05 path; checker OK.