# C vs C++ vs Rust for the Workshop compute core: refined answer

Built from three cheap-model drafts. Only claims I confirmed at the cited URL are kept. Priorities: 1) safety, 2) small code and few dependencies, 3) speed.

**[web-fetch]**: curl got 403, so the web-fetch tool read the page. **[side note]**: my reading, not a source.

## Bottom line

On priority 1 (safety), the confirmed evidence favors Rust over C and C++.
On priority 2 (small code, few dependencies), the confirmed evidence does not settle it.
On priority 3 (speed), the confirmed evidence does not settle it either.
Nothing I confirmed shows xAI's C/C++ choice applies to Workshop.

## Question 1. What each language gives and costs

### Memory safety

- NSA: "Commonly used languages, such as C and C++, provide a lot of freedom and flexibility in memory management while relying heavily on the programmer to perform the needed checks on memory references. Simple mistakes can lead to exploitable memory-based vulnerabilities." https://media.defense.gov/2023/Apr/27/2003210083/-1/-1/0/CSI_SOFTWARE_MEMORY_SAFETY_V1.1.PDF **[web-fetch]**
- ONCD: languages that "lack traits associated with memory safety and also have high proliferation across critical systems, such as C and C++." https://bidenwhitehouse.archives.gov/wp-content/uploads/2024/02/Final-ONCD-Technical-Report.pdf
- ONCD, same URL: "Using memory safe programming languages can eliminate most memory safety errors."
- CISA: new product lines "in a memory-unsafe language (e.g., C or C++) where readily available alternative memory-safe languages could be used is dangerous". https://www.cisa.gov/resources-tools/resources/product-security-bad-practices

- Chromium: "Around 70% of our high severity security bugs are memory unsafety problems". https://www.chromium.org/Home/chromium-security/memory-safety/
- Microsoft: "approximately 70% of security vulnerabilities that Microsoft fixes" are memory safety, "despite mitigations including intense code review". https://www.microsoft.com/en-us/msrc/blog/2019/07/we-need-a-safer-systems-programming-language
- [side note] Both are very large products. A small core may do better. No confirmed source measures that.

C undefined behavior:
- "there are no restrictions on the behavior of the program." and "Compilers are not required to diagnose undefined behavior". https://en.cppreference.com/c/language/behavior **[web-fetch]**

Rust:
- "If any of the rules are violated, the program won’t compile. None of the features of ownership will slow down your program while it’s running." https://doc.rust-lang.org/stable/book/ch04-01-what-is-ownership.html
- Limit: "unsafe only means that avoiding undefined behavior is on the programmer". https://doc.rust-lang.org/reference/behavior-considered-undefined.html
- Google's giflib rewrite: "all unsafe code was reviewed and judged to be correct by experts." https://bughunters.google.com/blog/scaling-memory-safety **[web-fetch]**

C++: I confirmed no quote on its safety rules or RAII. Only the NSA, ONCD and CISA quotes above cover it.

### Correctness tooling

- C/C++: AddressSanitizer's "runtime is not meant to be linked against production executables." https://clang.llvm.org/docs/AddressSanitizer.html
- Rust: "There are over 800 lints included in this crate!" https://doc.rust-lang.org/stable/clippy/

### Auditability and dependencies

I confirmed no claim here. The drafts say C is smaller to read and Cargo makes extra dependencies easy to add. I did not test those claims, so I cannot call them confirmed. This point is open.

### Speed

For Rust being fast enough:
- CISA: "Rust, Golang, and Swift have been used as system languages which can meet stringent performance and efficiency requirements while still maintaining memory safety." https://www.cisa.gov/sites/default/files/2023-12/CSAC_TAC_Recommendations-Memory-Safety_Final_20231205_508.pdf
- Google: Rust giflib "remained performance-neutral compared to the original C code." (giflib URL above) **[web-fetch]**
- xAI's own 2023 note: Rust "offers high performance, a rich ecosystem, and prevents the majority of bugs one would typically find in a distributed system." (x.ai URL in Question 2)

For C being faster:
- Musk: "Rust is a good language, but C is what you use for optimal performance on bare metal." https://x.com/i/status/2120220004578963572 It is a reply post, with no numbers.

No confirmed source compares the three on a Workshop-like workload. Speed is not settled.

### AI-written code

Mixed. Both sides:
- One study of 110 project files in 10 languages: "C showing an alarming 39.1% critical issue rate" and "Rust (0% critical issues)". https://carteryagemann.com/docs/Jinghao_Wang_ICCV25.pdf
- But models do worse on Rust: Pass@1 "from 0.38, 0.35, 0.28 to 0.75, 0.66, 0.46 on Python, C++, and Rust". https://arxiv.org/html/2502.19149
- In another study: "C++ shows the lowest success rates across all models, with scores ranging from 77.00% to 89.00%" (files free of compile errors). https://arxiv.org/abs/2502.01853 (full text PDF)
- Model C-to-Rust translation is risky: "All eleven release defective translations". https://arxiv.org/abs/2611.23839v1

Left out on purpose: one draft's "~19% single-shot pass" was wrong. The paper says o1 solved 15 tasks. https://arxiv.org/abs/2504.15254

## Question 2. Why xAI chose C/C++, and does it apply?

What xAI said:
- "We have dumped JAX/SGLang and rewritten the entire RL and inference stack from scratch in C/C++, which took some extra time." https://x.com/i/status/2120088070443655190
- At TomorrowX: "We want to get as close to the bare metal as possible in order to extract the highest performance from the hardware. The more layers of software abstraction that you have, the less performant your code will be." https://elonmuskarchive.org/video/tomorrowx-summit-2026-11

What they left:
- "While JAX itself is a pure Python package, jaxlib contains the binary (C/C++) parts of the library, including Python bindings, the XLA compiler, the PJRT runtime, and a handful of handwritten kernels." https://github.com/jax-ml/jax/blob/main/jaxlib/README.md
- xAI's earlier stack: "we built a custom training and inference stack based on Kubernetes, Rust, and JAX." And: "Rust has proven to be an ideal choice for building scalable, reliable, and maintainable infrastructure." https://x.ai/news/grok

Space systems, as a sample of the C case:
- ONCD, on space software: "the most widely used languages that meet all three properties are C and C++, which are not memory safe programming languages. Rust ... has the three requisite properties above, but has not yet been proven in space systems." (ONCD URL above)

What this does and does not show:
- xAI gives performance, fewer layers and control as its reasons. It shows no benchmark.
- No confirmed source says why xAI dropped Rust.
- ONCD says Rust has not been proven in space systems. It does not say Rust failed.
- [side note] Workshop ranks safety above speed. xAI's stated reasons are speed and control, so they do not carry over by themselves.

## Question 3. Recommendation and risks

What the evidence supports: Rust for the compute core, on priority 1 only.
- The sources above name C and C++ as the memory-safety risk. Rust code that breaks the ownership rules "won’t compile".

What is not settled:
- Priority 2, small code and few dependencies: no confirmed claim.
- Priority 3, speed: both sides have confirmed quotes. None is a Workshop test.

Risks if we choose Rust:
- `unsafe` blocks and calls into C still need expert review.
- Models write Rust worse on a first try (Pass@1 0.46 versus 0.66 for C++).
- "There is no formal model of Rust’s semantics for what is and is not allowed in unsafe code". (Rust Reference URL above)

Risks if we choose C or C++:
- NSA, ONCD and CISA all recommend memory-safe languages for new work.
- Large products still saw about 70% memory bugs after review.
- ONCD: "testing is a necessary but insufficient step". (ONCD URL above)

Next step: measure a small Workshop kernel in Rust and in C for speed and size. Until then, priorities 2 and 3 stay open.
