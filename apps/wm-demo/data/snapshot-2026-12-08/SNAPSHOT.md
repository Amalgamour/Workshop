# Input set for WM demo 01 (frozen, read only)

Taken Tue Dec 8, 2026, about 10:45 AM CST (11:45 AM EST) by Prima. Do not edit anything in this folder.

- `pages/`: copy of the `packs` branch of Amalgamour/Workshop at commit `7346621b57c391bc72a77b1552d0e4a6f948005f`. 22 pages. Kept per page: `log.jsonl`, faces `00.md` to `08.md`, and `05.NN/PACK.md`. Nothing else was kept.
- `golden/`: wf's own output over `pages/`, made with wf built from `workflow` tip `1034432b5b4375c0b3af3cd69ccdce386fc06f01` (D151). Run with `WF_ROOT=<this folder>`.
  - `book-board.txt`: `wf board` (one line per page).
  - `board-0404.txt`, `board-0408.txt`, `board-0423.txt`, `board-0424.txt`: `wf board <page> --all`.
  - The words `holder` in golden are wf's old label. D152 renames it "claimed by" (a later Codex-2 pass).
  - Do not compare `attention`, `age` or the `board time` line. They depend on the clock when wf ran.
- Scan: no token, key or password pattern was found in these files (ghp_, github_pat_, xai-, sk-, AKIA, PRIVATE KEY).
- `.gitattributes` in the parent folder turns off line-end changes so file hashes stay the same on Windows.

Model: Grok Bot (Prima)
