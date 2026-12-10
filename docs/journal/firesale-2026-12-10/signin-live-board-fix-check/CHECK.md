# Checker: sign-in live board fix (10 Dec 2026)

**Trial only.** Not seated.

Compare under review: `docs/journal/firesale-2026-12-10/signin-live-board-fix/NOTE.md` at builder tip `1a1e1c3bd3640fe140704ba29ade50c95a4b4590` on `firesale/signin-live-board-fix-2026-12-10`.

Baseline compare note: `docs/journal/firesale-2026-12-10/signin-live-board/NOTE.md` at `8fb2d296a031879d9f16ecf35823d87e0a711bb8`.

Prior checker failure (`firesale/signin-live-board-check-2026-12-10` at `d06fe35a75dc7a96874ae60e3646794cbeb34514`): the compare note repeated open-pass / “open work” framing wording at lines 19, 22, 46, and 67 without marking that wording stale or stating the settled claims rule.

**Settled claims wording (checker reference):** the claims table lists every live pass that still has a claim, including return and review, not only stored-tail open.

---

## Four prior failure sites (fix NOTE line numbers)

| Line | Prior baseline (`signin-live-board/NOTE.md`) | Fix note now marks stale + settled rule? |
|------|-----------------------------------------------|----------------------------------------|
| 19 | Framing-target table row quoted “holding open work” with no stale marker. | **Yes.** Line 19 adds *stale framing wording; settled rule: the claims table lists every live pass that still has a claim, including return and review, not only stored-tail open* after the quoted framing phrase. |
| 22 | Parked defaults row used “open-pass claim holders” with no stale marker. | **Yes.** Line 22 wraps **open-pass claim holders** with *(stale framing wording; settled rule: live passes with a claim, including return and review, not only stored-tail open)* and still says defaults stay with **Prima**, not Director. |
| 46 | Agreement item 3 said “open-pass holders from the log” with no stale marker. | **Yes.** Line 46 appends the same stale + settled-rule parenthetical after “open-pass holders from the log”. |
| 67 | Short-verdict **Agreement** cited spike defaults with no stale marker. | **Yes.** Line 67 adds an italic trailing clause: spike defaults still use stale open-pass / “open work” framing wording; settled rule is live passes with a claim, including return and review, not only stored-tail open. |

All four required sites now both label the repeated framing wording as stale and state the settled claims rule (wording aligned with the checker reference above).

---

## Goal 3 and scope (unchanged vs baseline; confirmed in fix note)

| Requirement | Fix NOTE citation | Confirmed |
|-------------|-------------------|-----------|
| Goal 3 is not secured login | Line 9: “That is **not** secured login” | Yes |
| Secured sign-in is later work, not Stage 2 | Line 9: “Secured sign-in is **later work**, not Stage 2 Workshop Manager scope.” | Yes |
| Lock the door is a later unnamed stage, not Stage 2 | Line 9: “lock the door, writer list, and machine account belong to a **later unnamed stage**, not Stage 2.” | Yes |
| Sign-in does not wait for lock the door | Line 9: “Sign-in itself does **not** wait for lock the door.” | Yes |
| Parked product defaults stay with Prima (not Matthew/Director) | Line 22: “stay with **Prima**, not Director”; gaps at lines 58–59, 69: “stays with **Prima**” | Yes |
| Trial only, not seated | Lines 3–4: “**Trial only.** Not seated.” | Yes |

---

## Other changes vs baseline

- **Path only:** compare content moved from `signin-live-board/` to `signin-live-board-fix/`; substantive body matches baseline except the four stale/settled annotations above (lines 19, 22, 46, 67).
- **No other edits:** settled-context block (line 9), live-board citations, agreement gaps table, gap verdict (line 69), and builder trailer (line 73) are unchanged from `8fb2d296…`.

---

## Verdict

**PASS** — fix compare note corrects the prior checker failure at lines 19, 22, 46, and 67; Goal 3 / Stage 2 / lock-the-door / Prima defaults / trial-only framing remain correct.

---

Model: Cursor (checker)