# cmd.rs hook for pack()

Start commit: b382c7c5debf274502d1d1f9371815f37915eb96
File: src/cmd.rs
pack() starts at line 363. The Prime check is line 365.
Do not edit any other line of src/cmd.rs.
Grok-3 may also be editing src/cmd.rs for why-first. This hook is only the pack() prime check.

## Old line (src/cmd.rs:365)

```
    must_be(p, who, "prime")?;
```

## New line (replace only that line)

```
    crate::pack_delegate::must_may_pack(p, who)?;
```

## Function after the one-line swap

```
pub fn pack(p: &mut Page, root: &Path, a: &Args, who: &str) -> Res<()> {
    p.lock_block(who, Some("05"))?;
    crate::pack_delegate::must_may_pack(p, who)?;
    not_halted(p)?;
```

No use-line is required. The path is crate::pack_delegate::must_may_pack.
No other cmd.rs edit. Do not change signoff, close, withdraw, grant, set-prime, or publish-pack in this hook.
Until this line is seated, wf pack still allows only the Prime. may_pack is the check the tests use.
