# Case Study: AM Music Academy Website Redesign
## A first complete, human-directed, AI-built delivery

**Project owner / Director:** Matthew John Fisher
**Builder:** an AI coding assistant working in a cloud sandbox, with GitHub access to one repository and no access to the live website
**Period:** October 12–13, 2026 (first commit Oct 12 14:35, last Oct 13 15:24, container clock; includes time waiting on the Director)
**Report type:** Research case study (single case, uncontrolled)
**Status:** Historical record; not governing law
**Written by:** the AI assistant that did the work. Authors share the blind spots of what they just wrote, so this should be independently reviewed before it is relied on.

---

# 1. Summary

A small music studio's WordPress site (built by a first-timer, "works but looks amateur") was redesigned as a custom theme, reviewed, corrected against reality, and put live.

The result: a new theme (v1.0.0 → v1.4.1 across 19 commits), a logo system, a style guide, deploy and test documentation, and a live site verified by crawl and headless browser.

The more interesting result is the **shape of the work**:

- The Director made every decision that carried risk or taste (palette, logo, wording, when to go live, what to remove).
- The AI built, tested, and proposed, inside a boundary: it could not touch the live site, the database, or the hosting account.
- Most real defects were found **after** local tests passed, by observing the real environment.
- Several defects were caused by the AI's assumptions, and several were found by the Director's observation. Neither side would have found all of them alone.

---

# 2. The brief

Redesign a WordPress site for a piano/voice/theory studio near St. Louis. Constraints:

- Warm, soft palette (it was "too blue"), high text contrast, simple and clean.
- Pages: Home, About, Book a Lesson, Contact, Student Portal, Tools & Curriculum, Studio Policies, Privacy, Terms, Blog.
- Policy/legal text **word for word** from the live site: restyle only.
- Blog posts are auto-published by an external tool, so standard WordPress posts must keep working.
- Third-party scheduling widgets (three scripts) must be kept as-is.
- Footer year must update automatically.
- Never put passwords, `wp-config`, database dumps, or uploads in the repository.
- Deploy manually by SFTP after testing. Home page first, in several palettes, for the owners to choose from.

Constraints that shaped the work but were not in the brief: the AI could not reach the live site at first (network policy), could not run WordPress in the sandbox, and could not load the third-party widgets from the sandbox.

---

# 3. What was delivered

| Area | Result |
|---|---|
| Theme | Custom WordPress theme, 31 files; templates for home, pages, blog, single post, search, 404; blocks-compatible styling for existing pages |
| Home page | Designed front page, rotating latest-five-posts carousel, Google reviews strip, three-step explainer, phone-only Call/Text/Book bar |
| Navigation | Dropdown menu (Student Information), always-present Book a Lesson button, blog link that works even before settings exist |
| Design system | Final palette "Sky Blue & Cream", fonts bundled in the theme, WCAG AA contrast verified by script |
| Brand | Logo (badge + "Music Academy"), icons, vector and PNG files, rebuild script |
| Documentation | README, local-testing guide, staging/go-live checklist, plugin recommendations, `styles.md` |
| Evidence | Verbatim snapshot of live page content, screenshots, preview renderer, contrast script |

---

# 4. Process, in order

1. **Cold start on the repo** (nearly empty) and a block on the live site (network policy). The AI read the environment documentation, told the Director exactly which setting to change, and continued with the work that did not depend on it. It did **not** invent the policy text.
2. **Theme and three palettes** built; rendered through a small stand-in for WordPress; contrast-checked; screenshots reviewed.
3. **Network opened.** Live content fetched. This changed the design: the real pages are WordPress blocks with their own colour presets, slugs differed from the AI's guesses, and a third widget existed that the brief had not mentioned.
4. **Director chose a direction** (sage with a little blue), then later asked for "more blue" and a redesigned logo.
5. **Features added on request:** latest-posts carousel, Google reviews link, call popup (later replaced by a phone-only bar), dropdown menu.
6. **Review samples:** three logo concepts and two colour schemes; Director chose, asked for more elegant lettering, then refined the idea of the name ("AM" should not appear twice).
7. **Install and debug on the real site**, with the Director as the eyes and hands (Section 5).
8. **AI reviewed the live site** by crawl and headless browser, found two further defects that no earlier test could have found, fixed them.
9. **Final menu fix**, Director confirmed, AI re-verified the live site.

---

# 5. Failures and corrections

This table is the most valuable part.

| # | What went wrong | Cause | How it was found | Fix |
|---|---|---|---|---|
| 1 | Could not read the live site | Sandbox network policy | Error on first fetch | Director changed the environment setting. AI continued with independent work meanwhile and did not fabricate legal text |
| 2 | Page names and web addresses guessed wrong ("book-a-lesson" vs the real "sign-up", etc.) | Assumption instead of observation | Fetching the live page list | Rebuilt around real slugs |
| 3 | A third scheduling widget on the Contact page was unknown | The brief listed only three | Reading the real page content | Left as-is in page content; templates made not to duplicate widgets |
| 4 | Misattributed the "Have Questions? Call Now" popup to a plugin | Inference from a script tag | Director pasted the real code snippets | Corrected immediately; popup later replaced by a quieter design |
| 5 | Documentation told the Director to set permalinks to "Post name" on the live site | Advice written for the test site leaked into the live checklist | AI re-read its own docs while answering a question about the blog | Corrected in the same session. Would have changed every post's web address and could have damaged links and search presence |
| 6 | Blog link "didn't work" | Director was running an **old copy** of the theme (v1.0.0); the fix had landed in v1.1.0 | Asking for the installed version number | Fresh download and clean re-upload. Separately, Live Preview cannot test address-based links; documented |
| 7 | Duplicate widgets on Sign up and Login | The check looked at raw page content; the live content produced the widget through a path the raw text did not show | **AI review of the live site** (the stand-in test had passed because the stand-in supplied raw content) | Check now inspects the finished page; each widget is added only if missing |
| 8 | Visitors would have seen plain fallback fonts | Something on the real site strips the Google Fonts link | **AI review of the live site** (invisible in every local preview) | Fonts bundled in the theme and declared with full addresses |
| 9 | Book a Lesson button vanished from the menu | A hand-built menu replaces the built-in one | Director's screenshots | Theme always supplies the button; seven behaviours tested |
| 10 | "AM" appeared twice in the logo lockup | Design oversight | Director's eye | Badge carries AM; text says "Music Academy"; text-only places say "AM Music Academy" |

Pattern: **local tests proved the code, not the environment.** Items 6–9 were environmental. The expensive lesson was that the stand-in for WordPress was a warm model of the real thing: it silently supplied conveniences (raw content, working cache, loadable fonts) that the real site did not.

---

# 6. How it was verified

- **Static:** PHP syntax checks on every file; a light review for unescaped output and direct-access guards (nothing found; this was a quick pass, not a security audit).
- **Rendered:** headless-browser screenshots (desktop and phone) of every page type, with real content from the live site and real blog posts.
- **Measured:** script checking every text/background colour pair against WCAG AA (all passed in the shipped scheme).
- **Behavioural:** carousel arrows, wrap-around and autoplay; font loading with zero third-party requests; menu rules tested against stand-in objects (seven cases).
- **Live:** crawl of all internal links (17 of 17 returned a page), console and failed-request capture, widget counts per page, favicon, analytics-tag count.
- **Director as ground truth:** everything involving the real admin screen, third-party widgets, caching behaviour, and installed versions.

**What could not be verified by the AI:** the scheduling widgets (blocked from the sandbox), behaviour inside a real WordPress install before the Director installed it, anything behind the admin login.

---

# 7. Observations relevant to the Librarian research

Offered as observations, not proofs. This is one small, ordinary project.

1. **Bounded authority held, and was useful.** The AI could not touch the live site; the Director owned every risky step (activation, plugin removal, social uploads). The AI produced rollback paths (re-activate the old theme) and put them in the documents. The boundary cost a few round trips (the network setting, theme installs, plugin removals) and prevented any damage.
2. **Management is the risk owner.** The Director chose palette, logo, wording and go-live timing. Several of those were taste or business decisions the AI could have preferences about but could not own. "Intelligence and responsibility are not the same axis" showed up as a practical workflow: the AI proposed options and recommended; the Director decided.
3. **Missing is a legal state.** When the legal text could not be read, the AI stated that and waited, rather than writing plausible text. Later, when the actual source of the popup was unknown, it guessed, was wrong, and the correction was cheap but real. The first behaviour is the one to keep.
4. **Triangulation did the real work.** The decisive evidence in several bugs was a mismatch between surfaces: the repository's version, the zip's folder, the installed theme's version, and the live page's HTML. Asking "what version is installed?" resolved a whole day of confusion in one answer.
5. **Warm assumptions are the failure mode.** The AI's stand-in WordPress, its guess about page slugs, and its guess about the popup source were all cases of silently filling a gap. Each was fixed by observing the real thing. The same mechanism the coldboot test targets.
6. **The unit of work was the governed iteration.** Build, show evidence (screenshot or measurement), receive correction, preserve the reason (commit message, documentation), continue. Errors were cheap because they were visible and reversible.
7. **State lived in files, not memory.** README, checklist, plugin guide, style guide and logo README were written so a different person, or a different model sitting cold, could resume. When a stale copy was discovered, the Director could rebuild a clean install from the repository and the documents alone.
8. **Independent pressure came from outside the author.** The most valuable defect reports were AI review of the live site (items 7 and 8) and the Director's real-world checks (items 6, 9 and 10). The author's own tests had passed.
9. **The Director's judgement arrived as short, specific corrections.** Examples: "It has to be set to custom for the allowed domains box to appear" (a correction to the AI's instructions), "We are duplicating the AM twice and I think that isn't needed," "No need to kill the existing website," and "We can ignore the old footer and just use your new one." Each saved time or prevented a mistake. They resemble habits described in the Librarian report: keep layers separate, don't duplicate, keep what is unknown open.

---

# 8. Economics and effort

- Elapsed wall-clock: about 25 hours from first to last commit, including waiting on the Director and the Director's own installs and checks.
- Active human hours, human review time, and model cost were **not measured**.
- No productivity multiplier is claimed. A fair comparison would need a baseline the project does not have.

If this is to be used as a data point, the next version of the experiment should log: Director interventions, number of defects found by the author's tests versus independent review versus the live environment, and time-to-recover for each.

---

# 9. What this did not prove

- That the site will perform well over months (no long-term data yet).
- That the theme works on every WordPress setup (it was tested on one live site and a stand-in).
- That the process transfers to work with higher stakes or less checkable results.
- Anything about internal states of the model.
- That the case is representative: it is a single small project by a capable Director.

# 10. What it did show

1. A small team of one human and one AI can deliver a complete, documented, live result in about a day of calendar time when the human owns the decisions.
2. Most defects that mattered appeared only in the real environment.
3. A stand-in environment can pass while the real one fails; the fix is to treat the real environment as a required test, not a final check.
4. Preserved reasons (documents, commit history, rollback plans) let work resume without memory.
5. The AI's best contributions were verification and honest correction, not first drafts.
6. The Director's best contributions were fast decisions, real-world observation, and dropping low-value work decisively (the old popups, the old footer, a full site wipe).

---

# 11. Reusable rules this project suggests

- **Ask for the installed version before debugging.**
- **Never write source-of-truth text from memory.** Quote it, link it, or say it is missing.
- **Test in the real environment, then re-test after the first real install.** Review the live result, not the intended one.
- **Write the rollback into every change** and put it where the human will look.
- **Keep two kinds of documents:** instructions for the person doing the work, and records for whoever resumes it.
- **Separate test-site advice from live-site advice** in every document. This was the single most dangerous slip.
- **When a human catches a defect, ask what class it belongs to.** Four of the ten failures were "the AI's environment was warmer than the real one."

---

# 12. Artifacts

All in the repository on branch `claude/youthful-ptolemy-oc1ugx`:

- `wp-content/themes/ammusic-academy/`: the theme
- `README.md`, `docs/`: setup, local testing, staging checklist, plugin guidance
- `styles.md`: fonts, colours, logo rules
- `branding/`: logo files and rebuild script
- `content-snapshot/`: verbatim snapshot of the live pages used as reference
- `preview/`: stand-in renderer, contrast script, screenshots

---

> **Local tests prove the code. The real environment proves the work.**
>
> **The AI built it. The Director owned it. The files will outlast both sittings.**

**End of case study**
