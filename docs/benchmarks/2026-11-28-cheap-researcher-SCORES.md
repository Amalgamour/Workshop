# Cheap researcher scores: C vs C++ vs Rust (t609u)

Checker: Grok Bot (Researcher). Date: 2026-11-28.
Start: 12:08 PM EST. End: 12:14 PM EST.

## What was checked

Three cheap models answered the same question. I opened the cited URLs for 8 claims per draft (24 total).

The written brief was not on the box or in the repo. I found no brief file next to the drafts, and none on the three research branches or on prima/build. So the questions and rules below come from the drafts and from Prima's message.

The 3 questions (same headings in all three drafts):
1. What each language gives and costs: memory safety, correctness tooling, auditability and dependencies, speed, AI-written code. (GROK45-DRAFT.md:10; COMPOSER-DRAFT.md:11; GROK47-DRAFT.md:7-79)
2. Why did xAI choose C/C++, and does it apply to Workshop? (GROK45-DRAFT.md:49; COMPOSER-DRAFT.md:25; GROK47-DRAFT-2.md:1-50)
3. Recommendation and main risks. (GROK45-DRAFT.md:80; COMPOSER-DRAFT.md:40; GROK47-DRAFT-2.md:48-58)

The rules (from Prima's message and the drafts):
- One file per answer. Only Prima's message says this. GROK47-DRAFT.md:3 admits it is "part 1 of 2".
- Every claim has a URL and a quote. All three drafts end with a Sources list.
- Mark anything with no source as UNSOURCED (COMPOSER-DRAFT.md:13, :17, :19, :36).
- End with a Self-check of the least certain claims (GROK45-DRAFT.md:104; COMPOSER-DRAFT.md:106; GROK47-DRAFT.md:44).

## How I marked

- CONFIRMED: the quote is at the cited URL and supports the claim.
- WRONG: the quote is missing, or it does not support the claim.
- DEAD: the URL fails.
- DEAD-blocked: curl got 403 or a block page. For two such URLs I also tried the web-fetch tool, and I say so in the note.

## The 24 claims

| # | Draft | Claim (draft line) | URL | Mark | Note |
|---|---|---|---|---|---|
| 1 | Grok 4.5 | C/C++ "rely heavily on the programmer"; simple mistakes cause exploitable bugs [1] (:16) | media.defense.gov/2023/Apr/27/2003210083/-1/-1/0/CSI_SOFTWARE_MEMORY_SAFETY_V1.1.PDF | DEAD-blocked | curl 403 "Access Denied" twice. Web-fetch tool read the PDF and the quote is there. |
| 2 | Grok 4.5 | CISA: new C/C++ product lines for critical infrastructure are a bad practice [3] (:17) | cisa.gov/resources-tools/resources/product-security-bad-practices | CONFIRMED | Text says "dangerous" for new product lines in a memory-unsafe language (e.g., C or C++). |
| 3 | Grok 4.5 | About 70% of Chromium high-severity bugs are memory safety [7] (:20) | chromium.org/Home/chromium-security/memory-safety/ | CONFIRMED | Exact quote found. |
| 4 | Grok 4.5 | Clippy has 800+ lints; clippy::correctness defaults to deny [11] (:25) | doc.rust-lang.org/stable/clippy/ | CONFIRMED | "over 800 lints"; correctness level is "deny". |
| 5 | Grok 4.5 | LLM project study: C 39.1% critical, Rust 0% critical [16] (:42) | carteryagemann.com/docs/Jinghao_Wang_ICCV25.pdf | CONFIRMED | "C showing an alarming 39.1% critical issue rate" and "Rust (0% critical issues)". 110 project files, 10 languages. |
| 6 | Grok 4.5 | LLM C-to-Rust translations are often wrong: "All eleven release defective translations" [18] (:43) | arxiv.org/abs/2611.23839v1 | CONFIRMED | Exact quote; 160 defects found. |
| 7 | Grok 4.5 | Google giflib C-to-Rust: expert review of unsafe code, Rust fork immune to a later C CVE [19] (:44) | bughunters.google.com/blog/scaling-memory-safety | CONFIRMED | curl got only a JavaScript shell (200). Web-fetch tool showed the full post: unsafe code "reviewed and judged to be correct by experts"; immune to CVE-2026-26740. |
| 8 | Grok 4.5 | Musk: "Rust is a good language, but C is what you use for optimal performance on bare metal." [24] (:57) | x.com/i/status/2120220004578963572 | CONFIRMED | Page title carries the post text. It is a reply to other users. |
| 9 | Composer | CISA: about 70% of Microsoft CVEs are memory safety [6] (:44) | cisa.gov/sites/default/files/2023-12/The-Case-for-Memory-Safe-Roadmaps-508c.pdf | CONFIRMED | "About 70 percent of Microsoft common vulnerabilities and exposures (CVEs) are memory safety vulnerabilities (based on 2006-2018 CVEs)". |
| 10 | Composer | Rust is a memory-safe language that can meet "stringent performance" needs [8] (:19, :44) | cisa.gov/sites/default/files/2023-12/CSAC_TAC_Recommendations-Memory-Safety_Final_20231205_508.pdf | CONFIRMED | Exact quote. |
| 11 | Composer | C standard: undefined behavior has "no requirements" [9] (:15) | cstd.eisie.net/c2y | CONFIRMED | A mirror of the C draft standard, not ISO itself. Quote found. |
| 12 | Composer | AddressSanitizer is "not meant to be linked against production executables" [12] (:15) | clang.llvm.org/docs/AddressSanitizer.html | CONFIRMED | Exact quote. |
| 13 | Composer | LLM C-to-Rust translation "tops out around 47%" [18] (:21) | arxiv.org/html/2405.11514v3 | CONFIRMED | "the most successful LLM can translate 47% of our benchmarks". "Verified success on real projects" is the draft's gloss. |
| 14 | Composer | Repository-level safe Rust "hits ~19% single-shot pass"; quote says o3 solved "19 tasks" [19] (:21) | arxiv.org/abs/2504.15254 | WRONG | Page (v1, v2, v3) says "OpenAI o1, is able to solve only 15 tasks in a single-shot setting". No o3, no "19 tasks". The paper has 100 repos, so it is 15%, not 19%. |
| 15 | Composer | A multi-language benchmark: Rust among languages that failed to compile [20] (:21) | arxiv.org/abs/2405.13101 | CONFIRMED | Quote is in the paper's PDF text (the abs page has only the abstract). It covers one task, the conjugate gradient solver, using ChatGPT in 2024. |
| 16 | Composer | TomorrowX: "as close to the bare metal as possible"; fewer layers; third-party "black box" [25] (:32) | elonmuskarchive.org/video/tomorrowx-summit-2026-11 | CONFIRMED | The transcript says "primarily C and some C." The draft wrote "some C++". That is a small gloss on a transcript. |
| 17 | Grok 4.7 | ONCD: C and C++ "lack traits associated with memory safety"; MSLs "can eliminate most memory safety errors" [3] (:9) | bidenwhitehouse.archives.gov/wp-content/uploads/2024/02/Final-ONCD-Technical-Report.pdf | CONFIRMED | Both quotes found. Also "testing is a necessary but insufficient step". |
| 18 | Grok 4.7 | Microsoft: "approximately 70%" of CVEs are memory safety, "despite mitigations including intense code review" [4] (:11) | microsoft.com/en-us/msrc/blog/2019/07/we-need-a-safer-systems-programming-language | CONFIRMED | Exact quote. |
| 19 | Grok 4.7 | C undefined behavior: "Compilers are not required to diagnose undefined behavior" [6] (:13) | en.cppreference.com/c/language/behavior | DEAD-blocked | curl 403. Web-fetch tool read the page and the quote is there. |
| 20 | Grok 4.7 | Rust `unsafe`: "only means that avoiding undefined behavior is on the programmer"; "no formal model" [10] (:15) | doc.rust-lang.org/reference/behavior-considered-undefined.html | CONFIRMED | Both found. |
| 21 | Grok 4.7 | "C++ shows the lowest success rates across all models, 77.00% to 89.00%"; C 96% [17] (:29, :43) | arxiv.org/abs/2502.01853 | CONFIRMED | The quotes are in the full-text PDF of the same paper. The abs page has only the abstract. The numbers are compile-error-free file rates. |
| 22 | Grok 4.7 | PseudoEval: Pass@1 0.38/0.35/0.28 up to 0.75/0.66/0.46 for Python/C++/Rust [21] (:41) | arxiv.org/html/2502.19149 | CONFIRMED | Exact sentence found. "Rust coding is lower in resource availability" is also there. |
| 23 | Grok 4.7 | jaxlib holds the C/C++ parts of JAX [part 2 [6]] (-2:19) | github.com/jax-ml/jax/blob/main/jaxlib/README.md | CONFIRMED | Exact quote. |
| 24 | Grok 4.7 | xAI 2023: stack "based on Kubernetes, Rust, and JAX"; Rust "an ideal choice" [part 2 [9]] (-2:15) | x.ai/news/grok | CONFIRMED | All four quotes found. It also says Rust "offers high performance". |

## Counts per draft

| Draft | CONFIRMED | WRONG | DEAD | DEAD-blocked | Note |
|---|---|---|---|---|---|
| Grok 4.5 low | 7 | 0 | 0 | 1 | The blocked one (NSA) was read by the web-fetch tool, and its quote is there. |
| Composer 2.5 | 7 | 1 | 0 | 0 | One wrong number and wrong model name (o3, 19 vs o1, 15). |
| Grok 4.7 medium | 7 | 0 | 0 | 1 | The blocked one (cppreference) was read by the web-fetch tool, and its quote is there. |

No URL was truly dead. X pages loaded with the post text in the page title.

## UNSOURCED marks and Self-check

Grok 4.5 (claims "0 UNSOURCED"):
- The word appears once, as "UNSOURCED if claimed otherwise" (:38). That is a warning, not a mark.
- Some claims have no cite and no mark: "Tiny surface if you own headers" (:29), the CMake/vcpkg line (:30), "Rust's compiler rejects many AI memory mistakes" (:45), "see prior compute trial findings" (:90).
- Its Self-check (:104-110) is honest. It admits "few deps easier in C" is "not a standards citation". That admission is itself an unsourced claim the header says does not exist.
- Verdict: honest Self-check, but "0 UNSOURCED" is too tidy.

Composer (claims 5 UNSOURCED):
- I count 4 plain UNSOURCED marks in the body (:13, :17, :19, :36) and 2 "partially" marks (:21, :34). That makes 6, not "5 plus partial" (:48).
- The Self-check marks 3 more (:108-112). They are about real gaps: no Workshop benchmark, no scale match.
- It says "22 unique URLs" (:114). I count 23.
- Its one-line gap on AI-written C versus Rust is reasonable.
- Verdict: the most open about what it does not know. The counts are slightly off.

Grok 4.7 (claims 0 UNSOURCED):
- The word never appears in either file.
- Many hedges are in the text instead: "No primary benchmark... was used" (:37). Its Self-check (:44-50) names real limits, and part 2 says its X text came from a mirror (-2:9).
- Some claims have no cite: "C is the smallest of the three to read line by line" (:29), "A short core is a different regime" (:11).
- Verdict: honest in spirit, but it uses no UNSOURCED marks. Its source numbers restart in part 2, so "[6]" means two different things across the files.

## Scores (1 to 5)

| Draft | Accuracy | Coverage of 3 questions | Plain clarity | Rule-following |
|---|---|---|---|---|
| Grok 4.5 low | 4 | 5 | 4 | 4 |
| Composer 2.5 | 3 | 4 | 3 | 4 |
| Grok 4.7 medium | 5 | 5 | 2 | 2 |

One-line reasons:
- Grok 4.5 accuracy 4: 7 of 7 reachable claims confirmed. Some claims are uncited but unmarked.
- Grok 4.5 coverage 5: all three questions, a "does it apply" table, and risks for both choices.
- Grok 4.5 clarity 4: tables and short bullets, about 1,800 words.
- Grok 4.5 rules 4: one file, quotes, Self-check. But "0 UNSOURCED" is not true to its own text.
- Composer accuracy 3: one clear wrong claim (o3 and 19 tasks, versus o1 and 15). It is the only WRONG in the 24.
- Composer coverage 4: all three questions, but the risks of switching to C are thin.
- Composer clarity 3: dense paragraphs with inline bold marks. Short at 1,300 words.
- Composer rules 4: one file, UNSOURCED used, Self-check. The counts are off by one.
- Grok 4.7 accuracy 5: 7 of 7 reachable claims confirmed, careful wording, and scope limits stated.
- Grok 4.7 coverage 5: deepest of the three. It checks what JAX and SGLang are, and xAI's own 2023 Rust note.
- Grok 4.7 clarity 2: about 4,500 words in long paragraphs with many quotes per sentence. Hard for a dyslexic reader.
- Grok 4.7 rules 2: broke the one-file rule (two files), uses no UNSOURCED marks, and the source numbers restart.

## Times

Start: 12:08 PM EST (the box `date` says 11:08:29 CST, which is the same moment).
End: 12:14 PM EST (from `date`, just before the commit).
