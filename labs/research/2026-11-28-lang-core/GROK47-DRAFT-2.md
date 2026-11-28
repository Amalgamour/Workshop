# C, C++, and Rust for the compute core (part 2 of 2)

Continues `GROK47-DRAFT.md`. That part compares the languages. This part asks whether the November 2026 xAI posts change the choice, then recommends, with the risks. Priorities remain: safety and correctness, then a small auditable body with few dependencies, then speed.

## What Musk posted

On 10 November 2026 he wrote: "We have dumped JAX/SGLang and rewritten the entire RL and inference stack from scratch in C/C++, which took some extra time." The same post says pre-training is done, "4.8 is in RL and the evals are starting to climb," and a soft rollout to Bot users would come "later this week" [1]. It contains no score, no hardware figure, and no comparison with the previous stack. He then answered "C with a little C++, but not too much" [2]. A later post says "(There's even some assembly)" and "This is tight code" [3]. Another says "we write our own headers and calculate our own time (includes leap seconds)" and that the new stack "is derived from incredible of work done by amazing engineers to create Starlink" [4]. The odd grammar is his. He does not say which Starlink code was reused, or whether the link is people, style, or source.

These lines were read from `api.fxtwitter.com` for those status ids, because the X API rejected this run for a missing billing scope. The same sentences appear on elonmuskarchive.org. I did not view the live x.com page.

## What they say they left

JAX "is a Python library for accelerator-oriented array computation and program transformation." The project says "This is a research project, not an official Google product" [5]. The Python package is not the whole implementation. jaxlib "contains the binary (C/C++) parts of the library, including Python bindings, the XLA compiler, the PJRT runtime, and a handful of handwritten kernels" [6]. SGLang "is an open-source inference framework" distributed as a Python package [7]. Its build file lists `setuptools-rust` and classifies the package as "Programming Language :: Python :: 3" [8]. So the public face they named is Python, and the numeric guts of JAX were already C and C++.

xAI's own 2023 engineering note said: "To create Grok, we built a custom training and inference stack based on Kubernetes, Rust, and JAX." It went on: "Rust has proven to be an ideal choice for building scalable, reliable, and maintainable infrastructure." Rust "prevents the majority of bugs one would typically find in a distributed system." "Given our small team size," they wanted "confidence that any code modification or refactor is likely to produce working programs that will run for months with minimal supervision" [9]. The Grok-1.5 note repeated the same trio: "a custom distributed training framework based on JAX, Rust, and Kubernetes" [10]. The 2026 posts do not say which of that Rust was removed, or why.

## Why a C stack is a plausible choice for them

Four facts are enough. None of them is a benchmark.

They describe leaving a Python research frontend and a Python serving framework [1][5][7], not leaving a small safe kernel. The heavy JAX pieces were already C/C++ inside jaxlib [6]. Owning that layer, instead of tracking an upstream research project, is a coherent engineering reason. It does not show that C beat Rust.

The authors he points at already write C. The stack is "derived from" Starlink work, by people who "write our own headers" and their own clock, "includes leap seconds" [4]. He calls the result "tight code" and says it contains assembly [3]. That is a team using the language it already ships, and keeping the right to drop to assembly. It is not a published bake-off.

ONCD's space section fits that team better than it fits a bookkeeping core. Space software must be "close to the kernel," "support determinism," and "must not have – or be able to override – the 'garbage collector.'" "The most widely used languages that meet all three properties are C and C++." Rust "has the three requisite properties above, but has not yet been proven in space systems" [11]. A Starlink group can treat "not yet proven in space" as a reason to stay in C. ONCD does not say Rust failed those three tests. It says fielded proof is missing.

The 2023 note's reasons for Rust (fewer distributed-systems bugs, refactors that still run, a small team) are the reasons a safety-first core would cite [9]. The 2026 posts do not retract them. They simply do not discuss them.

## Does that reasoning apply here

No, not as a reason to switch this core.

This choice is among C, C++, and Rust. It is not "leave JAX and SGLang." Part 1 records that all three can meet ONCD's no-garbage-collector constraint [11]. The thing Musk says he escaped is the Python layer and the outside project, which this core was never going to be.

This core is not flight software. "Not yet proven in space systems" is about space systems [11]. Using it as a general strike against Rust extends the sentence past the report.

Speed is the third priority, and the posts contain no speed number [1]. Assembly in their stack [3] shows they will specialize a hot path. It does not show the rest of the program should be C. Part 1's comparison is that Rust's ownership checks are claimed to be free at run time, and that no Workshop-like benchmark was used. Until this core is measured, a language switch sold as speed is a guess.

The matching xAI text for the first two priorities is the 2023 note, not the 2026 posts [9].

## Recommendation

Keep the compute core in Rust.

It is the only one of the three that refuses a class of memory and data-race bugs before a binary exists, without a garbage collector [11][12][13]. C is the smallest text, and in one study it compiled more often than C++ [14]. The C compiler is also not required to diagnose the memory bug [15]. C++ adds RAII, which is the right tool for resource lifetime, and its safety profiles still include notes the authors call "mere wishes" [16]. If a profile later says the safe code is too slow, keep the hot part small and reviewed. The book says memory-safety errors "must be within an `unsafe` block," so that block is the review [17].

Main risks of staying:

- `unsafe` and any call into C are the hole in the fortress. The CISA roadmap says the guarantee "is going to be qualified when data flows across these boundaries" [18].
- Rust still has "no formal model" of undefined behavior [19]. Miri "does not catch every violation" and knows it has no full specification [20].
- Models miss Rust more often on first try. PseudoEval's Pass@1 from pseudocode was 0.46 for Rust against 0.66 for C++ [21]. The compiler catches a class of those misses [12]. It does not catch a wrong numeric method. Release builds wrap overflow, and relying on that wrap "is considered an error" [22]. Prefer `checked_*` in this core.
- Cargo will fetch "the new dependencies and all of their dependencies" [23]. A near-empty list has to be a rule. `cargo audit` only catches known advisories [24].
- If this core ever has to share code with flight software, reopen the choice with evidence. ONCD's open item is real [11]. A post on X is not the evidence [1].

## Self-check

Least certain claims in this part:

1. The wording of the four Musk posts. Retrieval was a public status mirror, not the live page. See the note under "What Musk posted." A mirror can be wrong. The distinctive slip "incredible of work" is in [4] and is hard to invent, which is why I trust it more than a polished paraphrase, and still not as much as the page itself.
2. The reading that they chose C because a Starlink team already ships C, rather than because C won a measured contest against Rust. [4] supports "derived from" that work. It does not say "we benchmarked Rust and lost." The "no bake-off" claim is the absence of numbers in [1], which is weaker than a positive quotation.
3. jaxlib meaning the rewrite is "not a move off C." [6] shows JAX's binaries were already C/C++. Musk still said the RL and inference stack was rewritten from scratch [1]. I do not know how much of jaxlib they had been living on, or how much new C they wrote. The document does not invent that split.

## Sources

[1] Elon Musk, 10 November 2026, https://x.com/elonmusk/status/2120088070443655190 — "We have dumped JAX/SGLang and rewritten the entire RL and inference stack from scratch in C/C++, which took some extra time." Also: "4.8 is in RL and the evals are starting to climb."

[2] Elon Musk, 10 November 2026, https://x.com/elonmusk/status/2120090704043200865 — "C with a little C++, but not too much."

[3] Elon Musk, 10 November 2026, https://x.com/elonmusk/status/2120098433159880790 — "(There's even some assembly)." Also: "This is tight code."

[4] Elon Musk, 10 November 2026, https://x.com/elonmusk/status/2120097663794483601 — "we write our own headers and calculate our own time (includes leap seconds)." Also: "The new Grok AI/SI training and inference stack is derived from incredible of work done by amazing engineers to create Starlink."

[5] JAX README, https://github.com/jax-ml/jax/ — "JAX is a Python library for accelerator-oriented array computation and program transformation." Also: "This is a research project, not an official Google product."

[6] jaxlib README, https://github.com/jax-ml/jax/blob/main/jaxlib/README.md — "While JAX itself is a pure Python package, jaxlib contains the binary (C/C++) parts of the library, including Python bindings, the XLA compiler, the PJRT runtime, and a handful of handwritten kernels."

[7] SGLang README, https://github.com/sgl-project/sglang — "SGLang is an open-source inference framework for large language, vision-language, and diffusion models."

[8] SGLang `python/pyproject.toml`, https://github.com/sgl-project/sglang/blob/main/python/pyproject.toml — "setuptools-rust>=1.11". Also: "Programming Language :: Python :: 3".

[9] xAI, "Announcing Grok," https://x.ai/news/grok — "To create Grok, we built a custom training and inference stack based on Kubernetes, Rust, and JAX." Also: "Rust has proven to be an ideal choice for building scalable, reliable, and maintainable infrastructure." Also: "prevents the majority of bugs one would typically find in a distributed system." Also: "confidence that any code modification or refactor is likely to produce working programs that will run for months with minimal supervision."

[10] xAI, "Announcing Grok-1.5," https://x.ai/news/grok-1.5 — "Grok-1.5 is built on a custom distributed training framework based on JAX, Rust, and Kubernetes."

[11] ONCD, *Back to the Building Blocks* (February 2024), https://bidenwhitehouse.archives.gov/wp-content/uploads/2024/02/Final-ONCD-Technical-Report.pdf — "close to the kernel." Also: "support determinism." Also: "must not have – or be able to override – the “garbage collector.”" Also: "The most widely used languages that meet all three properties are C and C++." Also: "has not yet been proven in space systems."

[12] *The Rust Programming Language*, "What is Ownership?," https://doc.rust-lang.org/stable/book/ch04-01-what-is-ownership.html — "If any of the rules are violated, the program won't compile."

[13] *The Rust Programming Language*, "Extensible Concurrency with Send and Sync," https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html — "won't end up with data races or invalid references."

[14] "Security and Quality in LLM-Generated Code" (arXiv:2502.01853), https://arxiv.org/abs/2502.01853 — "in C with 96%." Also: "Less performance with the C++ programming language with 81.5%."

[15] cppreference, "Undefined behavior" (C), https://en.cppreference.com/c/language/behavior — "Compilers are not required to diagnose undefined behavior."

[16] *C++ Core Guidelines*, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines.html — "some comments are mere wishes that might inspire some tool builder." Also: "Manage resources automatically using resource handles and RAII."

[17] *The Rust Programming Language*, "Unsafe Rust," https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html — "Keep `unsafe` blocks small." Also: "any errors related to memory safety must be within an `unsafe` block."

[18] CISA, NSA, FBI, and partners, *The Case for Memory Safe Roadmaps* (December 2023), https://www.cisa.gov/sites/default/files/2023-12/The-Case-for-Memory-Safe-Roadmaps-508c.pdf — "The memory safety guarantees offered by MSLs are going to be qualified when data flows across these boundaries."

[19] The Rust Reference, "Behavior considered undefined," https://doc.rust-lang.org/reference/behavior-considered-undefined.html — "There is no formal model of Rust's semantics for what is and is not allowed in unsafe code."

[20] Miri README, https://github.com/rust-lang/miri/blob/master/README.md — "Miri does not catch every violation of the Rust specification in your program, not least because there is no such specification."

[21] PseudoEval (arXiv:2502.19149), https://arxiv.org/html/2502.19149 — "0.75, 0.66, 0.46 on Python, C++, and Rust, respectively."

[22] *The Rust Programming Language*, "Data Types," https://doc.rust-lang.org/book/ch03-02-data-types.html — "Relying on integer overflow's wrapping behavior is considered an error." Also names `checked_*`.

[23] The Cargo Book, "Dependencies," https://doc.rust-lang.org/cargo/guide/dependencies.html — "Cargo will fetch the new dependencies and all of their dependencies."

[24] Rust blog, cargo-audit 0.18 (4 September 2023), https://blog.rust-lang.org/inside-rust/2023/09/04/keeping-secure-with-cargo-audit-0.18/ — "`cargo audit` checks your project's dependencies for known security vulnerabilities."
