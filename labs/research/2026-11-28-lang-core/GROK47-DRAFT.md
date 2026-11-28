# C, C++, and Rust for the compute core (part 1 of 2)

First pass, 28 November 2026. Part 2 is `GROK47-DRAFT-2.md` (why the xAI posts do not transfer, the recommendation, and its risks). Merge by appending part 2 after this comparison.

The compute core is the protected heart. Priorities, in order: safety and correctness, then a small auditable body with few outside dependencies, then speed. The ruling on the table is Rust for this core only. The workflow tool is already Rust (task context, not re-checked here).

## Memory safety

C and C++ leave the checks to the programmer. The NSA says they "provide a lot of freedom and flexibility in memory management while relying heavily on the programmer to perform the needed checks on memory references," and "NSA recommends using a memory safe language when possible" [1]. The CISA/NSA roadmap calls them "memory unsafe programming languages" and says memory-safe languages "can eliminate memory safety vulnerabilities" [2]. ONCD names C and C++ as languages that "lack traits associated with memory safety" and says a memory-safe language "can eliminate most memory safety errors" [3].

The scale of the leftover bugs is measured on large products, not on a small core. Microsoft: "approximately 70% of security vulnerabilities that Microsoft fixes and assigns a CVE" were memory-safety issues, "despite mitigations including intense code review, training, static analysis, and more" [4]. Chromium: "Around 70% of our high severity security bugs are memory unsafety problems (that is, mistakes with C/C++ pointers). Half of those are use-after-free bugs," from "912 high or critical severity security bugs since 2015" [5]. A short core is a different regime.

In C, the standard does not define what a bad access does. cppreference: "there are no restrictions on the behavior of the program." Its examples include "memory accesses outside of array bounds, signed integer overflow, null pointer dereference." "Compilers are not required to diagnose undefined behavior" [6]. WG14 quotes the C standard: behavior "for which this document imposes no requirements" [7]. A reviewer can accept a line that the compiler then treats as impossible.

Rust checks ownership before it emits code. "If any of the rules are violated, the program won't compile. None of the features of ownership will slow down your program while it's running" [8]. For channels, `Mutex`, and `Arc`, "the type system and the borrow checker ensure that the code using these solutions won't end up with data races or invalid references" [9]. That sentence is about those tools, not a proof about every concurrent program. `unsafe` "only means that avoiding undefined behavior is on the programmer." The reference list of undefined behavior "is not exhaustive" and "there is no formal model of Rust's semantics" [10]. The book is explicit that `unsafe` "doesn't turn off the borrow checker" and that memory-safety errors "must be within an `unsafe` block" [11]. The CISA roadmap says Rust "can contain the 'unsafe' keyword" and that programmers should not use it to dodge memory safety. It also says the guarantees "are going to be qualified when data flows across these boundaries" [2].

C++ can make resource release follow scope. The Core Guidelines' rule R.1 is "Manage resources automatically using resource handles and RAII" [12]. The same document defines profiles for "type," "bounds," and "lifetime," and says enforcement "might be done by code review, by static analysis, by compiler, or by run-time checks." It also says "Rules with no enforcement are unmanageable" and that "some comments are mere wishes that might inspire some tool builder" [12]. RAII is a real gain over C for leaks. The profiles are not a rule that rejects a bad program the way [8] does.

## Correctness tooling

AddressSanitizer, for C and C++, reports "Out-of-bounds accesses to heap, stack and globals," "Use-after-free," and "Double-free, invalid free." "Typical slowdown introduced by AddressSanitizer is 2x." It "exits on the first detected error" and "does not produce false alarms" [13]. It only sees a path that runs. UndefinedBehaviorSanitizer instruments "Signed integer overflow" and "Dereferencing misaligned or null pointers," among other checks. For most checks the program "prints a verbose error report and continues execution" unless you ask it to trap [14].

Miri does the analogous job for Rust tests: out-of-bounds, use-after-free, uninitialized data, and data races. It "does not catch every violation of the Rust specification in your program, not least because there is no such specification." It also runs "one of many possible executions" [15]. So a green Miri run is not a proof.

Integer overflow is the numeric trap. In debug builds Rust panics. In release builds it wraps, and "Relying on integer overflow's wrapping behavior is considered an error." The standard library offers `wrapping_*`, `checked_*`, `overflowing_*`, and `saturating_*` [16]. In C, signed overflow is undefined [6]. For a compute core, the Rust methods make the choice visible. None of the three languages proves the formula. ONCD says "testing is a necessary but insufficient step" and that formal-methods "deployment remains limited" [3].

## Auditability

C is the smallest of the three to read line by line. The cost is the undefined-behavior rule: the source is not the whole meaning [6]. C++ adds RAII and a language large enough that its own guideline authors write "people can't remember many rules" and resort to profiles [12]. A 2025 study of model-written code called C++ "a complex language with many different standards (i.e., C++11, C++17)" and said models stumble on "libraries like STL" [17]. Rust moves a class of aliasing and lifetime mistakes into the compiler [8][9]. What a human still has to read as memory-safety risk is the `unsafe` block [11]. There is no closed formal model behind that compiler [10].

## Dependencies

Cargo's default is crates.io. Add one crate and "Cargo will fetch the new dependencies and all of their dependencies" and write exact revisions into `Cargo.lock` [18]. The lock is what you want after a set is chosen. The fetch is how a core stops being small. `cargo audit` "checks your project's dependencies for known security vulnerabilities" against the RustSec database [19]. That finds known bugs. It does not read the code for you. Clang's sanitizer examples are one file and a flag [13][14]. C and C++ do not force a registry. They also do not stop a later reader from adding one. The rule for this core is the same in all three: nothing goes in that has not been read. Cargo makes the slip one line.

## Speed

ONCD's space section states three constraints: the language must sit "close to the kernel," it must "support determinism," and it "must not have – or be able to override – the 'garbage collector.'" "Both memory safe and memory unsafe programming languages meet these requirements." C and C++ are "the most widely used languages that meet all three properties." Rust "has the three requisite properties above, but has not yet been proven in space systems" [3]. Rust's own performance claim is that ownership analysis is free at run time [8] and that "zero-cost abstractions" are "higher-level features that compile to lower-level code as fast as code written manually" [20]. This part states no ranking. No primary benchmark for a Workshop-like numeric core was used. Part 2 records that the Musk posts contain no numbers either.

## Models writing the code

PseudoEval asked ten models to turn pseudocode into code. Average Pass@1 rose "from 0.38, 0.35, 0.28 to 0.75, 0.66, 0.46 on Python, C++, and Rust, respectively." The authors say "Rust coding is lower in resource availability" in training data, and that Rust's gain from being handed the algorithm was the smallest of the three [21]. A second study, which did not include Rust, found "C++ shows the lowest success rates across all models, with scores ranging from 77.00% to 89.00%" of files free of compile errors, and blamed "syntax, library usage, and type system" [17]. In that write-up, one model was at "96%" compile-clean in C and "81.5%" in C++ [17]. Compile-clean is not "right answer." The useful split for maintenance is narrower than "C is easier": models more often get C to compile than C++, and more often get C++ through functional tests than Rust [17][21]. A Rust failure to compile is often the ownership rule doing what [8] describes. C will compile a memory mistake that rule rejects [6]. None of these papers is a study of a long-lived numeric core.

## Self-check

1. How far the Microsoft and Chromium "70%" figures move when the program is small and reviewed. Both sources are large products [4][5]. I use them as evidence that review does not delete the class, not as a forecast for this core.
2. "A failed Rust compile is often the safety rule." PseudoEval reports lower Pass@1 [21]. It does not say what fraction of the failures are borrow-checker errors rather than wrong APIs.
3. Leaving speed unranked. That is Rust's own zero-cost sentence [8][20] plus the absence of a benchmark I was willing to treat as a result for this workload.

## Sources

[1] NSA, *Software Memory Safety* (CSI), https://media.defense.gov/2023/Apr/27/2003210083/-1/-1/0/CSI_SOFTWARE_MEMORY_SAFETY_V1.1.PDF — "Commonly used languages, such as C and C++, provide a lot of freedom and flexibility in memory management while relying heavily on the programmer to perform the needed checks on memory references." Also: "NSA recommends using a memory safe language when possible."

[2] CISA, NSA, FBI, and partners, *The Case for Memory Safe Roadmaps* (December 2023), https://www.cisa.gov/sites/default/files/2023-12/The-Case-for-Memory-Safe-Roadmaps-508c.pdf — "memory unsafe programming languages, such as C and C++." Also: "Memory safe programming languages (MSLs) can eliminate memory safety vulnerabilities." Also: "software written in Rust can contain the 'unsafe' keyword." Also: "The memory safety guarantees offered by MSLs are going to be qualified when data flows across these boundaries."

[3] ONCD, *Back to the Building Blocks* (February 2024), https://bidenwhitehouse.archives.gov/wp-content/uploads/2024/02/Final-ONCD-Technical-Report.pdf — "such as C and C++." Also: "Using memory safe programming languages can eliminate most memory safety errors." Also: "close to the kernel." Also: "support determinism." Also: "must not have – or be able to override – the “garbage collector.”" Also: "Rust, one example of a memory safe programming language, has the three requisite properties above, but has not yet been proven in space systems." Also: "testing is a necessary but insufficient step." Also: "their deployment remains limited."

[4] Microsoft Security Response Center, "We need a safer systems programming language" (18 July 2019), https://www.microsoft.com/en-us/msrc/blog/2019/07/we-need-a-safer-systems-programming-language — "the root cause of approximately 70% of security vulnerabilities that Microsoft fixes and assigns a CVE (Common Vulnerabilities and Exposures) are due to memory safety issues." Also: "despite mitigations including intense code review, training, static analysis, and more."

[5] Chromium, "Memory safety," https://www.chromium.org/Home/chromium-security/memory-safety/ — "Around 70% of our high severity security bugs are memory unsafety problems (that is, mistakes with C/C++ pointers). Half of those are use-after-free bugs." Also: "Analysis based on 912 high or critical severity security bugs since 2015."

[6] cppreference, "Undefined behavior" (C), https://en.cppreference.com/c/language/behavior — "there are no restrictions on the behavior of the program. Examples of undefined behavior are memory accesses outside of array bounds, signed integer overflow, null pointer dereference." Also: "Compilers are not required to diagnose undefined behavior."

[7] WG14 N3974, quoting ISO/IEC 9899:2024 subclause 3.5.3, https://www.open-std.org/JTC1/SC22/wg14/www/docs/n3974.htm — "behavior, upon use of a nonportable or erroneous program construct or of erroneous data, for which this document imposes no requirements."

[8] *The Rust Programming Language*, "What is Ownership?," https://doc.rust-lang.org/stable/book/ch04-01-what-is-ownership.html — "If any of the rules are violated, the program won't compile. None of the features of ownership will slow down your program while it's running."

[9] *The Rust Programming Language*, "Extensible Concurrency with Send and Sync," https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html — "The type system and the borrow checker ensure that the code using these solutions won't end up with data races or invalid references."

[10] The Rust Reference, "Behavior considered undefined," https://doc.rust-lang.org/reference/behavior-considered-undefined.html — "`unsafe` only means that avoiding undefined behavior is on the programmer." Also: "The following list is not exhaustive." Also: "There is no formal model of Rust's semantics for what is and is not allowed in unsafe code."

[11] *The Rust Programming Language*, "Unsafe Rust," https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html — "`unsafe` doesn't turn off the borrow checker or disable any of Rust's other safety checks." Also: "any errors related to memory safety must be within an `unsafe` block."

[12] *C++ Core Guidelines*, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines.html — "R.1: Manage resources automatically using resource handles and RAII (Resource Acquisition Is Initialization)." Also: "people can't remember many rules." Also: "Rules with no enforcement are unmanageable for large code bases." Also: "some comments are mere wishes that might inspire some tool builder."

[13] Clang, "AddressSanitizer," https://clang.llvm.org/docs/AddressSanitizer.html — "Out-of-bounds accesses to heap, stack and globals." Also: "Use-after-free." Also: "Double-free, invalid free." Also: "Typical slowdown introduced by AddressSanitizer is 2x." Also: "AddressSanitizer exits on the first detected error." Also: "AddressSanitizer does not produce false alarms."

[14] Clang, "UndefinedBehaviorSanitizer," https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html — "Signed integer overflow." Also: "Dereferencing misaligned or null pointers." Also: "the instrumented program prints a verbose error report and continues execution upon a failed check."

[15] Miri README, https://github.com/rust-lang/miri/blob/master/README.md — "Miri does not catch every violation of the Rust specification in your program, not least because there is no such specification." Also: "Miri tests one of many possible executions of your program."

[16] *The Rust Programming Language*, "Data Types," https://doc.rust-lang.org/book/ch03-02-data-types.html — "Relying on integer overflow's wrapping behavior is considered an error." The same section names `wrapping_*`, `checked_*`, `overflowing_*`, and `saturating_*`.

[17] "Security and Quality in LLM-Generated Code" (arXiv:2502.01853), https://arxiv.org/abs/2502.01853 — "C++ shows the lowest success rates across all models, with scores ranging from 77.00% to 89.00%." Also: "C++ is a complex language with many different standards (i.e., C++11, C++17)." Also: "in C with 96%" and "Less performance with the C++ programming language with 81.5%."

[18] The Cargo Book, "Dependencies," https://doc.rust-lang.org/cargo/guide/dependencies.html — "Cargo will fetch the new dependencies and all of their dependencies, compile them all, and update the `Cargo.lock`."

[19] Rust blog, "Keeping Rust projects secure with cargo-audit 0.18" (4 September 2023), https://blog.rust-lang.org/inside-rust/2023/09/04/keeping-secure-with-cargo-audit-0.18/ — "`cargo audit` checks your project's dependencies for known security vulnerabilities."

[20] *The Rust Programming Language*, Introduction, https://doc.rust-lang.org/book/ch00-00-introduction.html — "By striving for zero-cost abstractions—higher-level features that compile to lower-level code as fast as code written manually—Rust endeavors to make safe code be fast code as well."

[21] PseudoEval (arXiv:2502.19149), https://arxiv.org/html/2502.19149 — "the overall Pass@1 rates on all difficulties increase from 0.38, 0.35, 0.28 to 0.75, 0.66, 0.46 on Python, C++, and Rust, respectively." Also: "Rust coding is lower in resource availability."
