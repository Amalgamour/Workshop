# Page hook for override-decline

This pass did not edit src/page.rs.
The command in src/cmd.rs builds the event and asks the page to append it.
Today that append is refused, because the kind is not in KINDS.
Do not put this kind inside an existing event.

File: src/page.rs
Lines at b382c7c5, still the same on 04043bf6 because this pass did not edit the file.

Replace the two arrays with these lines.

```
const KINDS: [&str; 21] = ["init", "prime", "grant", "face", "draft", "pack", "claim", "withdraw", "return-refused", "return",
    "check", "signoff", "close", "elevate", "answer", "finding", "halt", "resume", "lockout", "release", "override-decline"];

const PASS_KINDS: [&str; 11] = ["draft", "pack", "claim", "withdraw", "return-refused", "return", "check", "signoff", "close", "elevate", "override-decline"];
```

Do not add an apply arm that rewrites the old job line.
The event stays in the log.
order() already allows a pass kind that is not draft, pack, claim, return, check, signoff, or close, once the pass exists.
That is the same path elevate uses.

src/lib.rs is outside this grant.
A later pass must also dispatch the command.
The function is already cmd::override_decline.
The match arm is not in this hook, because this hook is the page.rs edit.
The return names that gap under authority needed next.
